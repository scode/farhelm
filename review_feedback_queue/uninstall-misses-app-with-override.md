# On a Mac, uninstall can remove Farhelm while an app started with a developer's override is open

Reviewed commit: 3c543c9d8cf879efc7266a0c6cee6e260714ee6d

## TLDR

On a Mac, uninstall is meant to refuse while Farhelm is open. It doesn't notice an app that a developer started with
both a `farhelm` program of their own and a data folder of their own. It then removes the installed app while that app
is still running.

## Details

Bucket: `other`. The definition of `highest` was considered, and no loss of user processes or data was found. Uninstall
keeps all data, ends no terminal (R-CR8RW), and stops only a supervisor recorded in one of the two data folders it knows
(`app_supervisors`, `crates/farhelm/src/uninstall.rs:478`). The override also exists for development only. A shown route
by which the open app loses a session or data once its files are gone would move this to `highest`.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced, and not run on a Mac.

Coverage check when recorded: not covered.

- `uninstall-stops-supervisor-before-noticing-app.md` is about an app that uninstall notices too late. Its plan,
  `plans/queue/rules-hosts-and-app.md` (PR 4), accepts that case in R-VXAVN and leaves this one out in so many words.
- `plans/queue/host-uninstall-is-complete.md` does not mention the override.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/farhelm/src/uninstall.rs:358` (`lock_and_recheck`) and `:264` (`hold_versions`)

Uninstall recognizes an open app by two kinds of lock, and this app holds neither:

- The helm lock of a data folder. Uninstall tries only the folder its shell selects and the default one
  (`runtime_state_dirs`, `:451`). The app uses another one when `FARHELM_DESKTOP_STATE_DIR` or `XDG_STATE_HOME` says so
  (`desktop_state_dir`, `crates/farhelm-desktop/src/bundle.rs:6`).
- The lock of the version it runs. With `FARHELM_DESKTOP_FARHELM` set, the app takes none (`supervisor_farhelm`,
  `bundle.rs:306-314`). R-NZQBG (`crates/farhelm-desktop/CONTRACT.md:112`) requires that, and
  `an_override_into_a_version_folder_is_not_held` (`bundle.rs:626`) tests it.

If the override names a program in the installed app's own version folder, the supervisor started from it does hold that
version (R-YHVRD), and uninstall refuses while it runs.

What the rules say: R-KRH2Q (`CONTRACT/install-local.md:605`) has uninstall read these locks "to keep an open desktop
app from running against an installation being removed".

Verify: on a test Mac, never on a real installation, open the installed app with both variables set, the override naming
a program outside the app, then run `farhelm uninstall`.

Fix: a decision is needed. Either accept the case in R-KRH2Q or R-VXAVN, with the reason, or let an app that runs from
an installed bundle hold its own version even with the override, which changes R-NZQBG and its test.

Confidence: confirmed from source that uninstall checks no lock this app holds. What the open app does once its files
are gone was not examined.

Possible cover: R-3A4GF (`CONTRACT/install-local.md:556`) leaves quitting the app to the user, "not a check the command
enforces". It does not mention this case, and R-KRH2Q promises the check on macOS.
