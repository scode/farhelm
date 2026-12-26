### What this was about

Narrowing a terminal or enlarging its text could permanently erase earlier output. A hidden tab could lose history
before anyone looked at it. The maintainer chose to keep the same text through a resize, allow fewer long lines and say
when earlier output is gone.

### Things you should know

Scrollback now has room for 12,000 ordinary lines of up to 200 columns each. A blank line counts too. A line that wraps
still costs the same amount of space against the limit. For example, 6,000 full lines of 400 columns fill the same
allowance. Output beyond the limit pushes out the oldest content. Scroll to the top to see the notice.

**An update can shorten an existing terminal's history even before the program prints again.** The landing monitor chose
the same limit and notice for existing sessions. A recovery gap takes priority over the scrollback notice. The separate
16 MiB checkpoint limit still applies. Restart still carries history into a blank terminal. Direct agents keep their own
transcript limits.

The helm and supervisor need matching versions to agree on which lines the viewer should keep. The grid protocol is
now 123. Existing terminal hosts can stay running. Saved sessions use a new snapshot version to distinguish a resize
from an upgrade, and the old format remains readable.

### Open questions and possible follow-ups

None for this change.

### PRs

- [#6926](https://github.com/scode/farhelm/pull/6926/changes) Keep scrollback when the terminal changes size.

### Checks run, reused and skipped

Recorded Linux x86-64 runs used `python3 scripts/record-test-run.py` and `cargo nextest run --locked` with four slots
and no retries. At `41c48f33` the emulator passed 134 tests, the grid model 148, and the selected protocol, supervisor
and GUI tests 365. They cover 10,000 styled lines reflowed beyond 100,000 rows, blank lines, hidden terminals, text
size, reattachment, both upgrade outcomes and the two notices. All nine release memory cases passed. Both new wrapping
cases initially failed at 111 MiB each (run `22896446-7520-49c8-b1a7-bbe12401d78c`). Storing repeated default cells once
per row brought the resize to 57 MiB, with a 58 MiB peak on returning to 200 columns. Natural wrapping used 59 MiB.
Including restore, the two peaks were 66 and 64 MiB against an 80 MiB budget.

- `-p farhelm-terminal-emulator` — `b79d9030-91b5-4fbc-b251-4fe686514088`
- `-p farhelm-grid-model` — `6d847a98-9489-46b1-9133-e43e954a3053`
- `-p farhelm-proto -p farhelm-grid-model -p farhelm-supervisor -p farhelm-gui --lib` with grid, fixture, history,
  resize, replay and snapshot filters — `7cb0c417-be2c-48c1-9f18-e9a7c6bbd7a1`
- `-p farhelm-terminal-emulator --release --run-ignored only --test memory` — `b7cde1e9-4c88-49e6-a494-5f1085158b6d`

The vendor patch reproduced the source tree exactly. Recorded `cargo test --locked` runs with the vendor manifests
passed for Alacritty (168 tests, `da284818-65e8-46e3-bc42-b37ed94b0a36`) and the paired crates (3 tests,
`47ea81cf-4c8b-4b36-94b2-624ce6b412f3`). Reused the standalone vte run at `76604b30` (62 tests,
`93d9dba8-affc-43db-80b3-27ff145e5a42`) because it has no dependency on the changed grid. Reused
`python3 scripts/check-gui-goldens.py --jobs 16 --scene terminal-*` at the same revision
(`7bb6da54-c740-4af7-a2ca-e8f2f1d5beff`). Extracting element construction for the screen reader test left the painting
code and reference scenes unchanged. No selected test reported a runtime skip.

The only later code edit changed the notice text. The visible and screen reader notice test passed again at `c4fd7726`
(`-p farhelm-gui --lib -E 'test(/trimmed_history_shows_its_notice/)'`, `10da13a4-fafd-4a43-9c66-f778b6567d37`). The
fragment, agent instructions, spec structure, test delays, Rust formatting and edited spec and vendor Markdown checks
passed. The spec checker reported 384 warnings, including a wording warning in the approved upgrade text. Skipped the
full workspace, private recordings and extended stress runs because the targeted tests exercise the changed paths,
including saved sessions and hostile output. No live installation was used.

### Review outcome

Two Opus High reviews led to fixes for memory use, repeated allocation, checkpoint warnings, accessibility coverage and
documentation. Independent reviews checked the need for the new snapshot version and row storage. Spec review deferred
to landing (#6855). The work follows the plan and its upgrade decision. Gemini 4 Neon High suggested one wording fix.
The notice now says “Earlier output was dropped to fit the scrollback limit” so users know output is missing even if the
program has printed nothing new.
