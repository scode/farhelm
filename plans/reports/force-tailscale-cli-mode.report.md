### What this was about

On a Mac where the Tailscale app is the only Tailscale installed, Tailscale hosts could not connect. The helm asks the
local Tailscale for the host's address and SSH keys by running `tailscale status --json`. With no `tailscale`
command-line tool on its PATH, it runs the executable inside `/Applications/Tailscale.app` instead. That executable is
both the app and the command-line tool, and outside a terminal (no `TERM` or `TERM_PROGRAM`, which is how the desktop
runs the helm) it tries to start the app instead. With the app already running it printed "Cannot run Tailscale GUI.
Another instance is already running." and exited successfully, so the helm got no status, showed "Could not read the
local Tailscale status", and the host stayed unreachable. Setting `TAILSCALE_BE_CLI=1` makes it answer as the
command-line tool.

You decided on the narrow fix: always set that variable on every Tailscale command the helm runs, independently of the
separate login-shell PATH problem (which stays its own TODO entry, as does showing failure details in the GUI), and make
the specs say that an app-only Mac is supported.

What changed:

- The status lookup always runs with `TAILSCALE_BE_CLI=1`, whichever executable was found and whatever the helm
  inherited.
- In Tailscale's userspace networking mode, SSH reaches the host through `tailscale nc`, run by OpenSSH through the
  user's shell. That command now also runs with the variable set. It is a small fixed `/bin/sh` script that is given the
  Tailscale executable, host and port, because the shorter forms break on some paths or shells. The variable is not set
  on `ssh` itself, so it does not reach sign-in helpers or anything SSH forwards to the host.
- The product spec for host connections now says an app-only Mac works without a terminal or a login-shell PATH lookup
  (rule handle R-8NGCK), and the helm's connection rule says discovery falls back to the app executable and that every
  Tailscale command gets the variable (R-4B4CD).
- The TODO entry is removed, and a changelog entry is added.

### Things you should know

- Nothing here ran against a real Tailscale app. The tests use a stand-in executable that, like the app with its window
  already open, refuses unless the variable is set, and they check that the helm sets the variable itself rather than
  passing on one it happened to inherit.
- The userspace proxy test runs the command the way OpenSSH does under each shell installed on the test machine. This
  machine has `sh` and `bash` but no `zsh`, so the `zsh` case was not exercised here; it runs on any machine with `zsh`,
  a Mac included.
- For a host in userspace networking mode, the proxy command text changed, so after the upgrade its shared SSH
  connection gets a new name and the existing cleanup of older connections removes the old one. Hosts in Tailscale's
  normal mode are unaffected.
- The review gate found that an existing discovery test would not have tested the app fallback on a Mac's
  case-insensitive disk (its fallback file stood beside the PATH entry and also answered as `tailscale`). The fallback
  file now sits in its own app-bundle folder.
- Two kept TODO entries still mention this fix as separate work: the login-shell PATH entry says "the separate
  `TAILSCALE_BE_CLI=1` fix makes that fallback work on its own", and the GUI failure-details entry opens "Separate from
  the login PATH and `TAILSCALE_BE_CLI=1` entry above". The plan said to leave the other entries untouched, so I did.

### Open questions and possible follow-ups

- Reword those two TODO mentions so they no longer describe this fix as pending. It is a small TODO edit; I recommend
  doing it whenever either entry is next touched.
- Try the fix on a Mac with only the Tailscale app installed (any build that includes it), ideally with a userspace-mode
  host, since `zsh`, the Mac's default shell, was not exercised by the tests here. I recommend it before the next
  release.

### The PRs

- #5708 fix: run tailscale in cli mode so a mac with only the app works (the variable on both Tailscale commands, the
  two rule updates, tests, the TODO removal, the changelog entry).

### Checks run, reused and skipped

- Recorder runs of the helm's Tailscale tests
  (`cargo nextest run -p farhelm-helm --lib -E 'test(ssh::tailscale::tests::)'`):
  - 164f747d: the first complete version, 13 of 13 passed.
  - bcfa5f05: after the review gate's fixes, 13 of 13 passed. Since then only a code comment changed.
- Mutation check: with the variable removed from both commands, both new tests failed as intended (31b7c1a6).
- On the final code: `cargo clippy -p farhelm-helm --all-targets -- -D warnings` and `cargo fmt` clean;
  `scripts/check-test-sleeps.py` found no delay without a rationale; `releasing/check-changelog.py format` ok;
  `scripts/spec-for check` 0 errors; `dprint check` clean on the changed Markdown files.
- Reused: nothing.
- Skipped: the rest of the helm tests and the end-to-end suites, since the change is confined to how the helm starts the
  Tailscale command and builds one SSH option, which the tests above cover; a run on a real Mac with the Tailscale app,
  which this unattended run cannot do.

### The review gate's outcome

- Code review gate (GPT 6.3 Astra at medium effort, as you chose): no problem in the product code. Three test findings,
  all fixed: the status test would have failed for a developer who already exports the variable (it now checks the
  variable the helm sets on the command directly); the discovery test's case-insensitive-disk problem above; and the
  shell probing could skip `bash` where `/bin/sh` is `bash` (it now runs each shell by its own name).
- Spec-compliance review (one review covering the PR and the whole plan): reviewed clean at the reviewed revision, then
  corrected locally before the push: one code comment said OpenSSH uses the user's login shell, where it uses `$SHELL`;
  the corrected comment is in #5708. It found the two rule updates match the plan word for word and the rules the plan
  had to keep still hold.
- User-facing text review: skipped, since no wording shown in the app changed.
