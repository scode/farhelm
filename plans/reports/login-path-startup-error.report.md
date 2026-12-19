### What this was about

After a Mac reboot, Farhelm could start without access to tools on the login shell's PATH. Retrying a host connection
kept using that same PATH. The old notice showed the lookup had failed but couldn't tell us whether it timed out.

You chose a longer wait and a startup error. On Mac and Linux the desktop now gives the login shell 30 seconds. If
Farhelm can't run the lookup, gets no usable PATH or times out, it explains what happened and what to check, then exits
before starting the helm or a supervisor. Reopen Farhelm to try again.

### Things you should know

A broken shell startup file can now keep the app from opening. Existing sessions keep running. The limit covers the
shell, not the entire launch. The Mac shows an alert and logs the error. Linux writes it to standard error. Neither
includes shell output or PATH values. A successful desktop launch resolves old warnings and leaves them in history until
cleared. Session shells still start with the original PATH, or the usual default if it was absent.

### Open questions and possible follow-ups

No decision needed. The session list guide still describes five-second PATH warnings and needs a refresh. The separate
host connection diagnostics plan covers unexpected output from Tailscale.

### PRs

- [#5728](https://github.com/scode/farhelm/pull/5728/changes) explains login shell failures at desktop startup.

### Checks run, reused and skipped

- Recorded Linux nextest runs 21af0942-c95a-4b49-b7e6-94d811e129cb and c8df48b0-29a3-48d1-8a5a-cf294b4b6dad each passed
  219 tests. The second repeated the selection with the final wording. Desktop library and helm and GUI notice tests
  covered both sides of the deadline, process group cleanup, refusal before startup, PATH handoff, relaunch, migration,
  resolution, clearing and feedback. Both ran
  `cargo nextest run -p farhelm-desktop -p farhelm-helm -p farhelm-gui --lib` with
  `-E 'package(farhelm-desktop) | test(notices::) | test(desktop_login_path)'`.
- Rustfmt, dprint on changed Markdown, whitespace, changelog format, test delays, agent instructions and spec checks
  passed. The instruction checker flagged an unrelated archive citation. The spec checker reported 494 warnings and no
  errors.
- No earlier results reused. Skipped unrelated suites and screenshot comparisons because no golden scene shows this
  notice. The Linux run checked Mac alert arguments but couldn't exercise the native alert.

### Review gate

Opus 5.5 high found no blocker. We corrected result-file error reporting, strengthened deadline and error tests and
clarified session PATH documentation. Both spec reviewers covered the single PR and whole plan. Reviewed, then corrected
locally to clarify that closing a panel with nothing unread sends no read request. The wording review led to two edits
explaining the OS error and timeout.
