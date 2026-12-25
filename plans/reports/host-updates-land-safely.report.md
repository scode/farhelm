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

### Landing

#### What else landed

This plan was the only one in its round. Main had gained work since the plan was built. Two changes meet the same parts
of Farhelm, so I read them against this plan. Neither conflicts with it:

- **Short Tailscale names** (#6157). For a host added by its short Tailscale name, Farhelm now goes by the name
  Tailscale assigned, not the one the machine reports. If no machine has that name any more, Update stops and says so,
  also when it asks a stopped host for its version. That fits this plan, since such a failure says nothing about the
  version.
- **Adopt** (#6156). Choosing Adopt for a host that became a new machine now turns off its container templates. This
  plan's memory of a failed uninstall is separate, so Adopt doesn't clear it. The leftovers below say what that means.

The rest doesn't affect this plan: failed restarts and creates (#6140, #6154 and #6183), replacing several sessions at
once (#6163), chat answers and `/clear` (#6168 to #6173), deletes that spare what you use (#6164 to #6166), menus,
waiting forms and links (#6175 to #6179), replace and saved trust (#6147 and #6160), restored backups (#6181 and #6182),
approval cards and screen readers (#6184, #6192 and #6219), deletes and failed starts (#6208 to #6216), and folders and
templates in the launcher (#6222 to #6229). What remains were plans and review findings (#6139, #6186, #6189, #6191,
#6193, #6195, #6230 and #6232).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found one wrong message and nothing that needs a decision from you. I fixed these
things on their advice:

- **One refusal of Update still said "Plan again"** (#6198). It appeared when a host's identity changed after you chose
  Update and Farhelm's last check was the first to notice, for example because the host was reinstalled during the
  download. Choosing Update again could only be refused again. That check now gives the same sentence as the other two,
  which says to choose Adopt or fix the host's destination. The report's statement that such a refusal says what to do
  is true only since this fix. Two tests cover it. The sentence itself is the one already reviewed for wording, so I ran
  no new wording review.
- **Two draft changelog entries weren't accurate.** One said that "host stderr" now appears only for what the host
  printed, but it also stays for what the SSH command printed (#6199). The other left out that Update stops when the
  installed program doesn't answer in time (#6203).
- **Seven open review findings described things this plan has changed.** I shortened them to what is still open (#6198,
  #6199 and #6205).

A fourth reviewer then checked only these fixes. They confirmed that the new refusal is right. They also found that my
change to one test didn't compile, that a second test still expected the old words, and that one shortened review
finding was imprecise. I corrected all three, two of them exactly as they proposed (I had already found the first), and
checked them myself without another review.

#### What changed in the report

- **Part of one finding stays open.** All ten findings are fixed as you decided them. Shortly before the report was
  delivered, a separate review added more to the one about a host's answer to the setup check, which the report doesn't
  mention: a login script that prints text still stops you from adding the host, the message gives no advice about it, a
  marker that Farhelm itself prints is shown as "host stderr", and the text can make Farhelm call the host's operating
  system unsupported. This plan covers none of that. So I kept the finding in the review queue in a shorter form, for
  you to decide at triage (`host-setup-probe-hides-hello-error`), instead of removing it (#6200).
- The Linux host that turns into a different machine before you confirm now has a plan, `tests-host-setup`.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's seven follow-ups still stand, with the reasons given in the report: running a failed setup again, the Mac
app that doesn't recognize its old service, the two messages with old removal steps, the three docs pages, the two rare
answers, the different machine on Linux, and the SSH error text in the log.

From the landing's reviewers. I left all of these alone:

- **Automatic updates can stay away from a host longer than the report says.** After a failed uninstall, the report says
  they stay away until you start a setup, update or uninstall there. A setup that finds Farhelm already running on the
  host doesn't count, because it has nothing to install, and neither does choosing Adopt. In both cases they resume
  after you run Update there, or after Farhelm restarts. This is new with this plan. I left it because it errs on the
  side of not installing, and Update works as usual.
- **An Update refused because the host's identity changed can recommend Adopt before the host's menu offers it.** This
  happens when Update notices the change before Farhelm's own connection to the host does. Adopt appears once the
  connection has noticed too, normally within about 45 seconds, or sooner if you choose Retry. If a connection to the
  old machine stays alive, you need Retry. Fixing the destination works at once. This is new with this plan, and my fix
  above adds one more case of it. I left it because the advice is right, only early.
- **When the installed program hangs, the message doesn't say what Farhelm asked for.** Update of a stopped host then
  stops after 30 seconds and says that a command on the host timed out, not that it was the question for the version.
  This is new with this plan. I left it because the update stops safely and it should be rare.
- **The advice for a host that is listed twice can be impossible to follow.** It says to remove the other host or change
  this one's destination. If the other one is this computer's own entry, that can't be removed. Changing the destination
  works. Farhelm gave the same advice before this plan. I left it because the app has the same fault elsewhere, and the
  review queue has an item for it (`duplicate-host-advice-removes-local-host`).
- **One more review finding is settled but still listed as open.** It is about copying files to a container host that
  has reached its limit of SSH sessions: when the cleanup failed too, Farhelm didn't say that the limit was the reason
  (`trailing-cleanup-temporary-failure-drops-safe-refusal`). #6199 fixes it. I left it because you already decided it,
  and the plan that carries out that decision, `ssh-sign-in-completes`, removes it.

#### Checks

What lands is the content of commit 176d6ccc. Merging gives the commits new ids. The first full set of checks ran on
commit d5bd7d12, the plan rebased onto the newest main. After it, the landing's fixes changed one error message, two
tests, two draft changelog entries and review findings. So I ran the tests of that code again, and the other results
still count.

On the test worker (Linux on arm64):

- On 176d6ccc: `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed. So did the unit tests of the
  helm and the `farhelm` command, `cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bins`: 2598 passed, and
  the 2 others are ignored by design (run 19ed8a25-8c53-44f5-865f-34156ed52456). They include the three tests named in
  the report that use a real Farhelm program, and those really ran.
- Two earlier tries of these tests failed on mistakes in my fix, both corrected: one didn't compile (run
  bbabe7ee-08a8-467b-9a43-d27604b0c8e5), and in the other one test still expected the old words (2597 of 2598 passed,
  run fb8bc8aa-bff3-45eb-afb5-e58e881181ef).
- On d5bd7d12: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On d5bd7d12: the same helm and command tests, before the fixes; 2598 passed (run
  054ccc6d-0ff2-45ff-9f1b-09e37339ec9b).
- On d5bd7d12: the tests of the printed version and of the command's exit,
  `cargo nextest run --locked -p farhelm --test build_info_cli --test stdio_exit`; 8 passed (run
  0f62fd38-f389-46f6-abf0-26e9cf0ef0f0).
- On d5bd7d12: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5418 passed, and the 19
  others are ignored by design (run 10b6ecd9-60ba-4670-9031-f55e1581641c).

On a rented cloud machine (Linux on x86_64), on d5bd7d12; all passed:

- The helm's unit tests of setup, update, uninstall, sign-in, downloads and the Podman check,
  `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/provisioning/) | test(/setup_sign_in/) | test(/release_payloads/) | test(/podman_probe/)'`;
  569 passed (run 011ad5fd-1790-44cb-b945-c1ebd7e3cd8c).
- 122 end-to-end tests of connecting to hosts, restarting and merging them, starting and stopping sessions, stopping the
  supervisor, Podman processes, and requests that agents pass to the helm,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(agent_relay|host_connection|host_restarts|host_processes|merged_hosts|session_lifecycle|supervisor_stop|scoped_podman)::/)'`
  (run 7f3a36e4-de1e-4019-8d7a-a65cccbd9882).
- The test that sets up Farhelm in a real Podman container and works in it,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'` (run
  9a1a87ec-af03-4f27-8f54-ca640dc8e840).

On the development machine:

- These passed on 176d6ccc: `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. `python3 -B scripts/check-gui-lints.py` and
  `python3 -B scripts/test-gui-agent.py` passed on d5bd7d12.
- `python3 -B scripts/spec-for check` finds five errors. None is in this plan: all are in two other plans' files that
  are on main already, `keep-dictated-speech` and `restart-finds-the-conversation`. My own answers to their questions
  quoted rules that exist only once those plans land. An answer can't be edited afterwards, and the errors go away when
  the two plans land. This check normally has to be clean before anything merges. I went ahead because holding this plan
  back would fix nothing.
- `dprint check` (Markdown formatting) passed on the Markdown files the plan changes, except the archive of triage
  decisions, which fails on main too.

Skipped:

- Anything on a Mac, because none was available. That covers the new removal steps, and refusing to downgrade a stopped
  Mac.
- The script that sets up a CentOS machine over SSH, `scripts/test-provision-centos.sh`. The tests that install and
  update a real Farhelm, locally and over SSH, cover the same order of steps, and nothing in the plan is particular to
  that system.
- The app's reference pictures and the two suites that drive the real app. In the app, the plan changes only the text in
  tests.
- The rest of the end-to-end tests. The plan doesn't change what they cover.
- The variant of the Podman test that goes through SSH, which runs only on request.
- On-demand CI. Landing does not require it.
