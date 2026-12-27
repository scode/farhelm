### What this was about

If you maximized the desktop window during its first second on screen, Farhelm could forget that choice on restart. The
zoom animation replaced the opening window bounds before Farhelm had saved them.

### Things you should know

Farhelm now reopens maximized. When you unmaximize, you get the opening window back if it still fits. If the window
opened maximized to begin with, Farhelm uses a safe size centered on the display. Where the desktop doesn't supply a
reliable position, Farhelm still centers the saved size.

Only the opening frame needs to be kept in memory. A later resize still replaces it once the window settles. Farhelm
still waits one second after the last change to write the file, or writes immediately on quit. The file format is
unchanged.

### Open questions and possible follow-ups

None. A crash during that first second can still lose the change. The plan keeps the delay so Farhelm won't save an
intermediate step of a zoom.

### The PRs

- [#7054](https://github.com/scode/farhelm/pull/7054/changes) remembers maximizing on first launch.

### Checks run, reused and skipped

On Linux,
`python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-desktop --lib -E 'test(/window_state::/)'`
passed 20 tests before review (`5e770d13-a0e0-4661-a7dd-9bfdf26270c1`) and 21 at `aca084e5`
(`a5b67295-984b-468e-94c3-ac27e15a2a80`). These cover quitting before the timer, reloading, fullscreen, ordinary resize,
display fit, unreliable positions and restoring a maximized window. Reused the second run for `ef08289c` because only a
comment changed. Skipped live window tests and unrelated suites because only the handling of reported bounds changed.
Rust and Markdown formatting, instruction, changelog, test-delay and TODO checks passed. The spec checker reported 371
warnings and no errors.

### Review gate

Opus high prompted reuse of the existing placement rule, clearer documentation and extra first-launch resize and
fullscreen coverage. No in-app wording changed, so the wording review didn't apply. Whole-plan spec review was clean at
`aca084e5`. I clarified a comment about when tracking starts and verified that correction locally at `ef08289c`.

### Landing

If you maximize the desktop window within a second of opening Farhelm for the first time, it now opens maximized next
time. Unmaximizing it brings back the window it first opened as, or a safe centered size when that isn't known or no
longer fits.

This was the only plan in the round. Since the work was based, main had gained one product change, #7052, which removed
the `· exp` mark from the line above the chat prompt. It touches neither the window code nor the rules for it, so the
two don't affect each other. The rebase had no conflicts, and the landing changed nothing in the pull request.

Two fresh reviews ran at landing, and both were clean. One checked the whole change against the product's rules and
followed it from opening the window through quitting and the next launch. The other compared it with everything main had
gained.

The first review noted two cases that can still go wrong. Both behaved the same before this change, and I left both:

- If the very first launch opens fullscreen and you go straight from there to maximized, Farhelm still doesn't remember
  the maximized window. It has never seen an ordinary window size to save. The reviewer found this by reading the code
  and doesn't know whether any desktop does it in practice. I left it because this plan was about maximizing from the
  usual opening window, and a fix needs care with the wrong state a window can briefly report just after leaving
  fullscreen.
- On a Mac, if you quit while the maximize animation is still running, Farhelm can save a step of the animation as the
  ordinary window and reopen unmaximized at that size. This can happen on any launch, including the first. The one
  second delay mentioned in the report doesn't prevent it, because quitting saves right away. I left it because Farhelm
  can't tell a step of the animation from a real resize, so it needs a different approach. The animation lasts a
  fraction of a second, so it should be rare.

I ran no new runtime tests. The rebase left the patch unchanged and main had gained nothing that affects the window
code, so I reused the executor's run of 21 passing window tests (`a5b67295-984b-468e-94c3-ac27e15a2a80`). Only a comment
has changed since that run. Nobody tried this in a live window, on a Mac or on Linux.

On the test worker (arm64 Linux), the Rust linter passed for the desktop app, both as normally built and with its agent
testing feature. I allowed one lint, because the supervisor's session start code already fails it on main (an error type
with one much larger case, `large_enum_variant`). It still needs a fix, and I left it because it is unrelated to this
work.

The spec check reported no errors and the same 371 warnings the executor saw. The formatting, whitespace, changelog,
instruction, TODO and test delay checks passed. Main now matches the tree I checked, apart from status lines in the plan
queue's index. I skipped the other test suites because only the desktop app's handling of its window size changed.

```sh
cargo clippy --locked -p farhelm-desktop --all-targets -- -D warnings -A clippy::large-enum-variant
cargo clippy --locked -p farhelm-desktop --all-targets --features agent -- -D warnings -A clippy::large-enum-variant
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed-Markdown>
cargo fmt --all --check
git diff --check <base> <tip>
```
