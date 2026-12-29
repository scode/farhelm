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
