### What this was about

A quick Enter or click on Launch could start an agent with higher permissions before the new mode appeared. On a host
that skips YOLO confirmation there was no second question. Even after the launcher redrew, a short window could leave
the permission controls offscreen.

### Things you should know

You chose to wait for the change to appear and keep YOLO and Custom visible to the left of Cancel on the Agent tab. That
wait covers keyboard and mouse picks, registered agents, and models chosen from search. Switching between Agent and
Command also waits for the new tab to appear. Farhelm ignores Enter and Launch clicks during that wait. A fresh press or
click starts the usual launch process, including YOLO confirmation when the host requires it.

An increase from Approve to Guarded waits too. Only YOLO and Custom get a red label. Remembered YOLO is visible before
the first agent pick, so Enter can still launch in one press. Enter directly on YOLO also keeps its one-press behavior.
Plain shells and Command have no permission label.

### Open questions and possible follow-ups

No product decision remains. Strict Clippy still fails on existing large enums in the protocol and direct-agent code and
redundant clones in two unrelated tests. I left those alone because the launcher fix changes none of those definitions
or tests.

### PRs

- [#7240](https://github.com/scode/farhelm/pull/7240/changes) waits for the new tab or higher permission mode to appear
  before launching.
- [#7259](https://github.com/scode/farhelm/pull/7259/changes) keeps the permission label in view while the form scrolls.

### Checks run, reused and skipped

All 651 selected launcher and template tests passed, including Replace and a 720 × 560 window with 41 registrations. I
inspected 30 changed pictures in light and dark themes and all 892 screenshot references matched. These results cover
`5ee0daae`. Afterward, I reran all four focused tests, including the three layout tests with the bundled UI font. All
four passed. The other edits were to the spec summary and archived PR link, so the rendering and broader test results
still apply.

Formatting, instruction links, changelog, TODO, test delay and spec checks passed for the edits. The full archive has
older formatting differences, so I checked the appended entries separately. I reused the 120 GUI lint demonstrations
from the first PR at `5bae6115` because their inputs and configuration stayed the same. GUI Clippy passed with just the
two reported lint categories forced to warnings. I skipped the wider test suite because the changes are confined to the
launcher.

Recorded runs on Linux x86-64 through the test recorder follow.

- `cargo nextest run -p farhelm-gui --lib -E <launcher and template selection>` passed 642 baseline tests
  (`25addcea-b04e-444a-b679-07a17a11663e`). One new test tried to Tab to an inactive tab
  (`3ec6214c-2dfb-4802-ac27-c7da82332461`). A template switch reproduced the intended focus state. Five focused tests
  passed (`4c8718a1-6028-4983-82a6-bbd94f00acad`), then all 648 (`512540c4-709e-45c2-bb9e-8eabe154389a`).
- The same command passed four footer cases (`975eaa89-4fa7-47eb-bde1-f503a8985c89`), the final 651-test selection
  (`b6bc39a2-5495-4e6a-8b02-834bc5174173`) and the focused rerun with real font metrics
  (`37be2d69-95af-489d-a155-ad0995341d3c`).
- `python3 scripts/check-gui-goldens.py --update` produced `52fc6994-1b07-487e-aba2-a1f7492eb9e2`. The same check
  without `--update` passed before and after the remembered YOLO correction (`804f74d6-4293-429f-86f0-5e30eeb041b2` and
  `77395785-eb54-4307-b2ea-f0ff5c08c2b4`).

### Review gate

Both Opus reviews led to corrections, including a check that a fresh Launch click works and a fix for remembered YOLO
before the first pick. The whole-stack spec review found that the layout tests needed real font metrics and that the
summary should mention YOLO before the first pick. An independent delta review verified both corrections. The
user-facing text review found no issues.

### Landing

Launch now waits until the change has appeared on screen when you pick an agent or model that raises permissions, or
select the Agent or Command tab. YOLO and Custom stay visible beside Cancel while the form scrolls.

This landed in the same round as stop-card-pinned-tab-summary, held-click-consent-changes, resize-scrollback-surplus and
ctrl-c-cancel-turn-commands. One of them, held-click-consent-changes, also decides when a click on Launch counts. It
ignores a click in Restart with… and Replace with… if the click would now stop or delete something you weren't warned
about when you pressed the button. A click now has to pass both checks, and neither weakens the other. Since the work
began, main had gained clarified documentation, safer uninstall advice, and a fix to the template editor. None of that
affects this plan.

Two independent reviewers checked the whole change again because it is about permissions. A third compared it with the
other plans and everything main had gained. None of them found anything to fix, and the code landed as delivered.

The reviewers noted that a few other ways of changing the form still don't wait. If you click a recent setup that uses
YOLO and then click Launch before the screen updates, the agent starts, and a host that skips YOLO confirmation doesn't
ask. The same goes for Undo on the permission warning when it brings back the Command tab, and for a search pick that
moves from Command to Agent without raising permissions. The window is a fraction of a second and you asked for that
setup yourself. I left these alone because they worked this way before and your decision covered picking an agent and
switching tabs. Making them wait too would be a small follow-up if you want it.

This plan's draft release note overlaps an unreleased one about pressing Enter right after switching launcher tabs. I
left both, because the drafts are combined when the release notes are written.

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

**Skipped.** I ran nothing on a Mac. This change is in the shared launcher and has no Mac-specific part.
