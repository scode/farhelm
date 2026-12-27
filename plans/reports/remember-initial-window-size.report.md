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
