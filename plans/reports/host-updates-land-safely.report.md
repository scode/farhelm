## What this was about

Setting up, updating or uninstalling a host could go by an outdated picture of that host, or tell you something that
wasn't true. The review queue held ten such cases. On 2026-12-24 you decided to fix all of them. Reading the code, all
ten were still there, though one, the Mac reinstall, rests on macOS behavior that nobody has tested. All ten are fixed,
with the limits listed further down.

What could go wrong on the host (the first item covers two of the ten):

- **A long download made the last checks worthless.** Farhelm signed in to the host and checked it, and only then
  downloaded the files to install, which can take minutes. A password sign-in could expire meanwhile, so the
  installation failed. A newer Farhelm or the Mac app installed on the host meanwhile was written over. Farhelm now
  downloads first, then signs in and checks.
- **A stopped host could be downgraded.** Update refuses a host that runs a newer Farhelm, but it learned the version
  only from a running one. A stopped host with a newer version was quietly put back on the older one, which could then
  refuse the host's newer database. Update now asks the installed program for its version. If that is newer, it refuses
  and names both versions.
- **An automatic update could undo an uninstall.** If an uninstall failed partway and the host came back, an automatic
  update installed Farhelm there again. Automatic updates now leave that host alone until you start a setup, update or
  uninstall there.
- **An update could report success with the old version still running**, because a supervisor started by hand, or by the
  Farhelm app on a Linux host, kept the updated one from starting. Automatic updates could then install the same files
  again and again, disconnecting your session views each time. The update now fails, names both versions and says to
  stop the other supervisor first. The new files stay installed. An automatic update that fails this way isn't tried
  again until the host reconnects.
- **Reinstalling by hand on a Mac could reconnect to the old version**, because Farhelm's background service outlives
  the app. The manual removal steps now restart the Mac before the app goes to the Trash.

What Farhelm told you:

- While Farhelm downloads, the open host row now says "Downloading Farhelm" instead of listing every step as waiting.
- "Host stderr" no longer introduces Farhelm's own errors, such as a file missing on this computer or a wait that timed
  out. What the `ssh` program prints, for example that a connection was refused, still carries that label.
- Update of a host whose identity changed, or that is listed twice, is refused in one plain sentence that says what to
  do and names the other entry instead of an internal number.
- When a host's answer to the setup check can't be understood, for example because a login script there prints a banner,
  the error says what was wrong with the answer. Before, it said that the connection had closed. It doesn't name the
  login script.

## Things you should know

- **A failed download now comes before any other refusal.** You may read that a download failed on a host that would
  have been refused anyway. If you are adding a host and Farhelm starts running there between the plan and your
  confirmation, a failed download also fails the Add, although nothing had to be installed. Adding the host again finds
  it.
- **A host with a password may ask twice.** After a long download, the setup or update you started can ask for the
  password again. An automatic update doesn't ask twice; if its sign-in expired, it fails before it changes anything on
  the host.
- **An installed version that can't be read doesn't stop Update.** If the program is missing on a stopped host, or
  prints something else, Update goes ahead as before, because it is also how such a host gets working again. Only a
  connection that fails, or a program that doesn't answer within 30 seconds, stops the Update, before anything on the
  host changes. A development version of Farhelm on this computer can't compare versions either, so its Update still
  goes ahead, as it does on a running host.
- **Update no longer starts a stopped host that has a newer Farhelm.** On a remote Mac, where Farhelm may not run after
  a reboot, Update used to be a way to start it. If that Mac has the newer version, update Farhelm on this computer
  first, or start Farhelm on the Mac itself.
- **On a stopped host, Update checks only the installed version.** It can't see whether the host's database is too new,
  whether the installed version is too old to be updated directly, or whether the host belongs to another Farhelm that
  this one doesn't already know about. You decided that the owner check can stay out; the rules now state all three gaps
  (`R-V0PFN`, `R-QPEP8`).
- **What `farhelm --version` prints is now a promise.** Farhelm versions released from now on read it on hosts with
  newer versions, so changing its format would silently switch the downgrade refusal off for them. A test and a rule
  hold it in place (`R-1ABB0`).
- **Farhelm forgets a failed uninstall when it restarts.** After that, an automatic update can install Farhelm on the
  host again. Updating Farhelm on this computer is the likeliest way to get there, because it restarts Farhelm and
  leaves every host on an older version. Your decision allowed forgetting. Remembering it would need a database change.
  Retrying the connection or editing the host's entry doesn't end the protection.
- **The check for an old version still running applies to published releases only.** Files that a development version
  installs from a staged folder carry no version to compare with.
- **Three tests that use a real Farhelm program had stopped running, and run again.** Two install and update it, locally
  and over SSH. The third checks that uninstalling ends a terminal that is still running. Since the switch to Rust
  1.100.1 on 2026-12-23 they no longer found the built program and skipped themselves without failing. The first two
  cover the installation this work reorders, so I fixed the lookup in the first PR.
- **Nothing about the Mac reinstall was tried on a Mac.** That a new installation really connects to the old background
  service is likely but unconfirmed. That the service keeps running after you quit, and that nothing starts it again
  before the app is opened, comes from reading the code. The restart does no harm if the problem turns out not to exist.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Running a failed setup again can still downgrade a stopped host**, or start installing on one that belongs to
  another Farhelm. I left this because your decision and the rule are about Update, and the review queue already has it,
  not yet triaged (`setup-rerun-downgrades-silent-host`). Fixing the version half is now cheaper, because Setup can ask
  the same question Update asks.
- **The app doesn't recognize its own old background service.** The finding offered this as an optional second fix:
  after a reinstall, the app would notice that the service it finds was started from the app in the Trash. I left it
  because it depends on what macOS reports for such a program, which only a test on a Mac can settle. I recommend it
  only if someone runs into the problem despite the new steps.
- **Two messages still give the old removal steps.** When an installation is too old to update, the installer prints
  steps for removing it by hand that don't mention the background service. So does `farhelm uninstall` when it can't
  lock the installed files. The plan limited this fix to the install document. The review queue already has an item for
  both messages, not yet triaged (`manual-removal-messages-omit-background-service`).
- **Three documentation pages are behind.** The uninstall page lacks the restart. The page on managing hosts describes
  the downgrade refusal only for a host that is running. That page and the settings page also don't say that automatic
  updates skip a host after a failed uninstall. Code changes don't edit those pages, so I left a note for the next docs
  refresh.
- **Two rare answers still read as a closed connection**: a login script banner of fewer than four bytes, and a program
  that prints something and exits before Farhelm has sent its first message. In both, Farhelm sees the same thing as
  when a connection drops. I left the first because it can't be told apart, and the second because the plan counts that
  error as a closed connection and it should hardly happen over SSH. I recommend leaving both.
- **On Linux, a host that turns into a different machine before you confirm is not noticed.** If its address starts to
  lead elsewhere between the plan and your confirmation, and nothing answers there, Farhelm uses the old plan on the new
  machine. On a Mac it checks again and stops. This was so before. You already decided on 2026-12-24 to fix it, as a
  separate item that is still waiting to be carried out (`linux-setup-skips-host-recheck`), so I left it there.
- **An automatic update can write a host's SSH error text to Farhelm's log.** This happens when planning the update
  fails. The review queue already has it, not yet triaged (`automatic-update-logs-host-error-text`), and it was so
  before this plan, which adds one more question to the host that can fail there. That entry found no way for a password
  or code you typed to end up in the log. A review of this work read the rule more strictly: once you have answered a
  sign-in question, no SSH error text may be logged at all (`R-9AFPY`). Nobody has reproduced it. I left it because it
  concerns logging rather than the ten findings. I recommend settling it with that queue item.

## The PRs

Bottom to top:

- [#6196](https://github.com/scode/farhelm/pull/6196/changes) downloads the files before the last checks on a host.
- [#6197](https://github.com/scode/farhelm/pull/6197/changes) shows that Farhelm is downloading.
- [#6198](https://github.com/scode/farhelm/pull/6198/changes) states Update's identity refusals in plain sentences.
- [#6199](https://github.com/scode/farhelm/pull/6199/changes) stops showing Farhelm's own errors as host output.
- [#6200](https://github.com/scode/farhelm/pull/6200/changes) says why a host's answer to the setup check can't be
  understood.
- [#6201](https://github.com/scode/farhelm/pull/6201/changes) fails an update when the old version still answers.
- [#6203](https://github.com/scode/farhelm/pull/6203/changes) refuses to downgrade a stopped host with a newer Farhelm.
- [#6205](https://github.com/scode/farhelm/pull/6205/changes) keeps automatic updates away after a failed uninstall.
- [#6206](https://github.com/scode/farhelm/pull/6206/changes) restarts the Mac in the manual removal steps.

## Checks

Run on the finished stack, on a rented Linux machine:

- `cargo clippy --locked -p farhelm-helm -p farhelm --all-targets -- -D warnings`: clean.
- The tests of host setup, update and uninstall, of sign-in during setup, of the release download, of launching in
  environments, and of what `farhelm --version` prints: 694 of 694 passed, none skipped (recorder run
  `d5c25b9a-9294-4606-8743-05350b7349d9`). They include the three tests named above that use a real Farhelm program. The
  command was
  `cargo nextest run --locked -p farhelm-helm -p farhelm -E '(package(farhelm-helm) & (test(/provisioning/) | test(/setup_sign_in/) | test(/release_payloads/) | test(/launch/) | test(/podman_probe/))) | binary(build_info_cli)'`.
- The app's tests of Update: 15 of 15 passed (run `a7f9a0e8-ebab-4b02-8e05-bf8f73dbf30d`).
  `cargo nextest run --locked -p farhelm-gui -E 'test(/hosts::update/)'`.

Earlier runs failed on mistakes in this work's own new tests (three tests in all) and on two compile errors. All were
fixed before the final run.

Run here on the finished text: formatting, the rules checker, the changelog format, the check on waits in tests, and the
instruction file check. All passed.

Skipped:

- **Anything on a real Mac**, because none was available to this run. That covers the new removal steps and the
  downgrade refusal on a stopped Mac.
- **The rest of the test suite**, because nothing outside host setup changed except test text in the app.
- **The app's screenshot comparison**, because no layout changed. The open host row shows other words in an existing
  place.

## Review gate

- **Code review:** each PR had one review by a fresh Opus agent at high effort. None found a blocking problem. They
  raised about 30 small points. All are fixed except the program that prints something and exits, described above.
- **Rules review of the PRs that edit rules** (6196, 6197, 6201, 6203, 6205): no rule was violated. Three wording points
  were corrected, without another review.
- **Rules review of the whole stack:** no rule was violated. It found one test that still expected an old wording, and
  one rule that didn't say when an unreadable version does stop an Update. Both are fixed. Two shorter reviews then
  checked the fixes. The first asked for one more wording fix and for the settings documentation page to be listed under
  the rules about updating hosts. The second was clean. Afterwards I corrected one rule number in a comment without
  another review.
- **Review of the texts users read** (Gemini 4 Neon): eleven wording fixes, all taken. They also reword some older
  messages next to the new ones, for example "timed out waiting for the supervisor to connect".
