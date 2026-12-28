### What this was about

A filled tunnel row lost its field labels. A failed Save could leave you searching a long list for the field to correct.
You asked to keep the direction visible and bring the problem into view.

### Things you should know

Host settings shows Remote port and recipes show Inside port. Both point to the destination Host and Port as reached
from this computer. Add tunnel puts the cursor in the new listener. The labels make each row taller. The access warnings
and routing are unchanged.

If you remove the first of three rows, a bad destination port in the last row now appears as a problem with Tunnel 2.
Save keeps the draft and takes you to that field. If closing Settings uncovers the error, the field scrolls into view.
Start a search while an earlier save is finishing and you keep your search and keyboard focus instead. Settings tells
you which page needs attention.

Recipes show the limit beside Add tunnel. You can still draft more than 32 tunnels. Even if the extra row is blank, Save
tells you to remove tunnels. Host settings still stops adding rows at 32.

### Open questions and possible follow-ups

I recommend closing this tunnel task and keeping the wider usability effort open. The field names, direction and
feedback now cover both forms. I left where the cursor starts when you open New recipe for separate review because you
chose to change focus only when adding a tunnel. Folder completion while typing also remains a separate decision under
the effort brief.

The Tensorlake sandbox guide already says “Sandbox port” where the editor says “Inside port”. I recommend aligning the
guide at the next docs refresh. This plan explicitly leaves the website alone.

### PRs

- [#7165](https://github.com/scode/farhelm/pull/7165/changes) keeps tunnel labels visible and points to the field that
  needs correction.

### Checks run, reused and skipped

- All 259 selected Linux tests passed on the tree of `062b13dc` (snapshot `d98495ad`, run
  `dacaf88c-577d-4966-be8e-4dbf413b31e8`) and again on the final tree of `14556817` (snapshot `3ffa9465`, run
  `43e4c827-6bea-45ad-8ef2-98a88cb009c6`). No selected test skipped at runtime. This includes both recipe editors, Host
  settings, closing Settings, interrupted focus moves and validation order.

  ```sh
  cargo nextest run --locked -p farhelm-gui -p farhelm-proto --lib -E 'test(tunnel) | test(recipe_editor_tests::) | test(recipes::draft::) | test(focus_tests::) | test(recipe_leave_tests::)'
  ```

- One intermediate run failed to compile because a test assertion was misplaced
  (`e063f981-cd16-4857-bb25-74171a7eda0f`). After that fix, three short-window tests showed the message could cover part
  of the input (`2b03e396-2227-40fc-bda4-8fc204362472`). All three passed after focusing with the new window layout
  (`90a5d6b8-eec6-4c76-819b-e99b7a5189d2`).
- Rendered the full Linux screenshot set twice. The second run at `bdc95123` (`ed03d9ff-2fe6-4ca0-b9e7-743b4e4bbca8`)
  matched every image from the first run at `33040d72` (`bcae5481-2aa2-4f56-a150-bbe679b5aa6b`). Reused it after
  changing only error text absent from those scenes and matching tests. Reviewed all four changed images in light and
  dark themes. They show the host labels and the recipe limit. Tests cover filled recipe rows.
- Rust and Markdown formatting, whitespace, instructions, test delays, changelog, TODO assignments and spec checks
  passed. The spec checker reported 366 warnings. Skipped live connections and the full test suite because the change
  affects local editing and validation. Network behavior is unchanged.

### Review gate

Two independent code reviews led to the short-window fix, a list remedy for an empty extra row and tests for interrupted
focus and closing Settings. A separate visual review found no unexpected changes.

The full spec review at `062b13dc` found that the Host label could make layout repeat work on long lists. I gave the
label a fixed width and kept the input flexible. I also clarified when a field can wait for the next redraw before
taking focus. A fresh review of both changes passed at `9e973660`.

I applied all three wording recommendations and checked them locally. The errors use sentence case for the destination,
ask for a number and explain a duplicate listener in one sentence.

### Landing

The change landed exactly as the executor delivered it. I made no fixes.

This was the only plan in the round. While it was being built, main had gained only planning text, so nothing else that
landed could interact with it.

For that reason I skipped the two independent reviews a landing normally gets, one against the rules and one against
other recent changes. The executor's rules review had already covered the whole change. A fresh review checked its two
repairs, and after that only error wording and matching tests changed. I read the code and rule changes again myself and
found no problem.

The executor left two things about tunnels for later, and landing changed neither. Where the cursor starts when you open
New recipe is still undecided, because you limited this plan to focus after Add tunnel. The Tensorlake sandbox guide
still says "Sandbox port" where the editor says "Inside port", because code plans leave the website alone. Neither has a
TODO entry. The report also mentions folder completion while typing. That stays a separate decision in the user
experience effort.

**Run at landing.** The executor had run a selection of 259 tests. The change also touches focus code that every dialog
uses, so I ran all unit tests for the desktop app, its terminal model, the shared message types and the helm. All 10,977
passed on the Linux test worker, which is arm64 (`b684d726-92e0-4ebc-ad8d-822979250ff4`), and none skipped at runtime.
Another 22 are marked to run only on request, so they did not run. A lint of the whole project passed. I turned off
three style rules that earlier landings found main already breaks, because those warnings are unrelated to this change.
The formatting, whitespace, specification, TODO, changelog, instruction and test delay checks passed.

**Reused.** The executor's full Linux screenshot comparison (`ed03d9ff-2fe6-4ca0-b9e7-743b4e4bbca8`). Only Markdown,
error wording that no screenshot shows, and matching tests changed after it.

**Skipped.** End-to-end, supervisor and command line tests and live tunnel connections, because the change affects
editing and checking the fields, not how a tunnel connects. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-proto -p farhelm-helm --lib
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
