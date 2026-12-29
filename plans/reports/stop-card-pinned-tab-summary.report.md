### What this was about

Someone reading the Always allow notes could scroll past the tab count in a Stop approval. If a terminal tab opened
then, the buttons stayed visible while the change from protecting tabs to closing them went unseen. You chose to keep a
live summary directly above the buttons.

### Things you should know

A displayed zero, even a last-known zero, means Farhelm refuses this Stop if any tab is open when it checks. A positive
or unavailable count gets an amber warning that Stop will close all open tabs. The existing 700 ms pause on changes
still applies. This changes what people see, not what an answer authorizes. The zero check still covers only this
request. A saved permission can survive a refusal.

In a window too short to pin the summary, a change in count, availability or freshness scrolls it into view once without
moving focus. You can scroll away. Returning to an approval also reveals a change that happened while another request
was open. When the keyboard needs to land on Copy ID and both cannot fit, the warning can be brief. Farhelm draws it
before scrolling to Copy ID, including when the other request disappears.

### Open questions and possible follow-ups

No product decision remains. I kept the approved wording. The reviewer suggested replacing “Stop will refuse if any tab
is open.” with “Farhelm won't stop the session if any tab is open.” and “Open terminal tabs unavailable” with “Open
terminal tab count unavailable”. The latter warning continues with “Stop will close all open tabs.”

### PRs

- [#7256 — Keep the tab warning visible when approving Stop](https://github.com/scode/farhelm/pull/7256/changes)

### Checks run, reused and skipped

On the final tree, the two focused return tests passed, then all 174 approval and covered-link tests passed. Earlier
runs exposed an outdated layout expectation, test setup errors, and missed scrolling on return and withdrawal. Each
reproduced behavior now has a passing regression test. Rust formatting, changed Markdown, test delay checks, changelog
format, instruction checks and spec checks passed. The last two reported two unrelated citation warnings and 366 spec
warnings respectively. I checked the appended archive entry separately because formatting the entire archive flags older
frozen entries.

I inspected and published both changed images in light and dark themes. The full Linux pixel comparison passed at
`d5342e76`. I reused it because the later scroll changes require switching requests and do not affect the captured
scenes. Strict Clippy stopped on an existing large enum warning in the protocol crate. A nonfatal run at `d5342e76`
found no warnings in touched files. It predates the keyboard recovery fixes. I skipped unrelated suites because the
changes are confined to the approval display and scrolling.

The recorder captured these Linux runs.

- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/withdrawing_the_focused_request/) | test(/returning_to_a_stop_card/)'`
  passed in 06dd6ca2-41b7-46cc-9d2b-4eb83bf2108c. Earlier focused runs reproduced the missed warning on return
  (53de65e5-d104-4ea3-bc28-09a8589512a3), withdrawal (bd373e74-e222-4fa3-815b-2d20749e80d8) and the offscreen keyboard
  landing (049e662a-9308-4e44-93dc-eed09636a73f). An incomplete fixture invalidated
  fd4814b5-b1c9-43f7-a461-b165352c253e.
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^approvals::/) | test(/covering_the_link_panel/)'` passed
  in e4eb5479-b44c-48e1-9f46-0d195b057673. The old layout assertion failed in 8d51c9ef-720f-43d5-972f-6bb4ac2fae78 and a
  repeated-switch fixture failed in 7056d437-810c-48ce-972c-849ac8a4f546.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed in 7d7c37d3-76aa-4993-b582-269f7991685f after the image update
  in 17ca20e7-4fc8-41a8-b451-b89ec95b59c2.

### Review gate

Opus High flagged a missed warning on return, outdated comments and pending image publication. All three are resolved.
The full spec review and two follow-up reviews covered automatic keyboard recovery, delayed layout changes and the
matching product summaries. The last review was clean. Gemini 4 Neon High reviewed the combined wording once. I retained
the approved labels as explained above.

### Landing

A Stop approval now keeps a live summary of the open terminal tabs directly above its buttons, so the warning that Stop
will close them stays in view while you read the rest.

This landed in the same round as launcher-yolo-visible-before-enter, held-click-consent-changes,
resize-scrollback-surplus and ctrl-c-cancel-turn-commands. None of them changes this approval.
held-click-consent-changes protects the Stop buttons in the session header and menus, which are separate from it. Since
the work began, main had gained clarified documentation, safer uninstall advice, and a fix to the template editor. None
of that affects this plan.

Two independent reviewers checked the whole change again because it is about approving Stop. A third compared it with
the other plans and everything main had gained. None of them found anything that had to be fixed, and the code landed as
delivered.

Both reviewers thought one part does more than it's worth. It applies when the keyboard moves to an approval, either
because you returned to it or because the one you had open went away, and the window is too short to fit both the
warning and Copy ID. Farhelm then draws the warning for a single frame and scrolls to Copy ID. Nobody can read it in
that time. The reviewers believe the app's minimum window size rules this out, so you'd only see it if the desktop
ignored that minimum. The extra code and tests could be removed so Farhelm goes straight to Copy ID. I left them because
they do no harm, and removing them would mean dropping the promise to show every change once, which is a product
decision.

**Run at landing.** I ran the tests and the lint on all five plans together, on Linux cloud machines because the test
worker couldn't be reached. After that I only corrected two code comments and removed a fixed item from the review
feedback queue, all in resize-scrollback-surplus, so the results still apply. The source checks ran on the final
version.

- All 7,734 unit tests of the desktop app passed (`24523221-254c-4429-92d2-688c354a6645`). Another 28 aren't part of a
  normal run and were left out.
- The full screenshot comparison matched (`09c7e56d-1618-4810-bea9-cf12e6e3e29f`).
- All 3,093 supervisor unit tests passed, with 12 left out of a normal run (`fcb6f243-c7ab-40ec-b47f-3196eb5b8869`).
- The terminal tests passed: 138 for Farhelm's terminal code, with 22 left out of a normal run
  (`253ab7ee-0483-4188-9bf0-a84306c29d24`), 168 for the bundled terminal library
  (`d4374c2a-3bc7-4681-ae84-00c193c7f88b`), and 3 that test that library together with its bundled parser
  (`48f8c757-2e11-459f-a804-e20f993e6865`).
- The 98 checks of the script that drives the app for testing passed (`0561e986-6c38-4017-a4ba-73dc3f7858b1`).
- The lint passed for the desktop app and the terminal code, and I allowed three kinds of warning that main already had,
  because fixing them means changing code these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed. The Markdown formatter
  complains only about older entries in the archive of triage outcomes, which must stay as they are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
python3 scripts/check-gui-goldens.py
cargo nextest run --locked -p farhelm-supervisor --lib
<terminal emulator, bundled terminal library and paired terminal tests>
python3 -B scripts/test-gui-agent.py
cargo clippy --locked -p farhelm-gui -p farhelm-terminal-emulator --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** I didn't inspect the changed pictures again after the executor did. The code landed unchanged, and all the
pictures still match.

**Skipped.** I ran nothing on a Mac. This change is in the shared approval display and has no Mac-specific part.
