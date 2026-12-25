# Signing in to a host over SSH completes

## What this was about

Farhelm signs in to remote hosts with your own SSH. Ten review findings described cases where that sign-in, or the work
right after it, failed without need, acted on the wrong machine or said something unhelpful:

- **Tailscale's browser check was hidden.** Tailscale can ask you to confirm an SSH connection in the browser. It sends
  a link and waits. Farhelm showed nothing, and the sign-in timed out.
- **A jump host failed with some shells.** When your shell's startup file replaced `PATH`, every sign-in through a jump
  host failed.
- **A late answer didn't count.** A password typed just before the question's two minutes ended left SSH no time to
  finish. SSH now gets at least its ordinary time after an answer: 20 seconds for sessions, 15 for setup.
- **Two sign-ins to one machine.** The second one gave up with an internal message about a deadline. It still gives up,
  but now says that another sign-in hasn't finished and, if its prompt is still open, to finish or cancel that first.
- **A failed setup sign-in hid the reason.** It left out part of what SSH printed, and why a login that succeeded left
  no usable connection.
- **SSH config blocks made for a tunnel** (`SessionType none`, `StdinNull yes` or `ForkAfterAuthentication yes`) kept
  the host from connecting.
- **Setup and Update could switch machines.** With Tailscale, every step looked the host's name up again. If the name
  moved, part of the work went to another machine.
- **A new host with its own alias was refused** when its address was the same as another host's alias. A new host
  without an alias of its own is still refused then, but now before Farhelm contacts the machine.
- **Errors named the SSH address** of a host that has an alias, in the app and to agents. Farhelm's sentences about a
  version mismatch and about a container's host now use the alias. SSH's own words can still show the address, and so
  can the error that lists the machines a Tailscale name matches.
- **A stopped upload lost its reason.** When a container host's SSH session limit stopped an upload and then its cleanup
  too, the message no longer named the limit. Another change had already fixed this; here it only gets its test.

On 2026-12-24 you decided that adding, updating, removing and resuming a host never leave you stuck, that failures are
explained where you are looking, and that Farhelm doesn't act on a machine it did not check. You also decided to show
the Tailscale link and say that the host sent it, and to accept that SSH's own words can show an address. You approved
the new texts of the six rules that needed it. Two of them gained a few sentences since; see "Things you should know".

All ten findings are settled.

The work was finished once before and then stopped, because the required review of on-screen wording couldn't run on the
machine it was built on. The landing monitor answered that on your behalf: it ran the review itself and handed over six
findings. This round applied them and moved the PRs onto main as of 2026-12-25.

## Things you should know

- **The browser check.** The sign-in dialog shows the whole link with **Open link** and **Cancel**, and waits up to two
  minutes. Farhelm can't see when you approve the link, so the extra time after a late answer doesn't apply here: an
  approval in the last seconds can still be cut off, and the host then waits until you press **Sign in**. Farhelm can't
  tell a connection check from another Tailscale link, such as one that adds a device to your network. So the dialog
  says that the host sent the link, and to approve it only if Tailscale asks about this SSH connection.
- **It wasn't tried against a real Tailscale check.** The tests use Tailscale's wording as known from public reports.
  Farhelm looks only for an address at `login.tailscale.com` in a finished line. If Tailscale sent the link without
  ending the line, the dialog wouldn't open and the sign-in would time out as before.
- **At least two kinds of check still time out as before.** One is a check from a self-hosted Tailscale control server,
  whose links are at another address; the approved rule accepts that. The other, which wasn't tried, is probably a check
  that a jump host itself asks for: SSH may throw away what the connection to the jump host prints, and then Farhelm
  never sees the link.
- **Several links share one time limit.** If the host sends another link, the dialog shows the new one, with what is
  left of the first one's two minutes. Otherwise a host that keeps sending links could hold the sign-in open for good.
- **Sign-in ignores `LogLevel` in your SSH config.** Farhelm always signs in at `INFO`, because a quieter level would
  hide Tailscale's link. So a `DEBUG` there no longer has an effect on sign-in, and with `ERROR`, more of SSH's own
  lines compete for the two that an error shows. Nothing changes for Farhelm's other SSH commands: most follow your
  config, and those for containers and for building sandboxes already set their own level.
- **Changing the address of a host with containers shows the check too.** That feature reached main while this plan
  waited. It signs in the same way, so it gets the link, the new messages and, after an answer, the extra time without
  code of its own.
- **Farhelm now needs OpenSSH 8.7 or newer on the computer it runs on** to connect to remote hosts. Every system Farhelm
  supports has it.
- **A Tailscale host that changed after Farhelm checked it and before the work started** is refused before anything is
  changed on it. That covers its address, its SSH keys and the network path, so a changed path alone is also refused.
  The message says to choose **Re-run** or **Update**. A host you were adding stays in the list.
- **The connection for sessions still finds the machine for itself.** Farhelm uses one SSH connection for setup and
  Update and another for sessions, and it checks the second one at the end of the work. If it reached another machine
  than setup or Update used, the run fails and says to check the host's destination in Host settings and choose
  **Retry**. The host stays connected to the machine it reached, as the approved rule says. On a first setup, Farhelm
  has then also recorded that machine as this host. So once you correct the destination, it asks whether to adopt the
  right machine as a new installation.
- **The app gives up on a setup sign-in after 165 seconds instead of 150** if the helm never says how it ended.
  Otherwise it could have given up just before a late answer succeeded.
- **An alias change** reaches an error that is already shown for a host only with the next connection attempt.
- **Two rule texts say more than the ones you approved.** The rule about sign-in questions now also says that a further
  Tailscale link gets only what is left of the first one's two minutes (R-REZPK). The rule about aliases lists more
  places that already showed the address: the expanded rail, the header of a host's actions menu, and the dialogs for
  removing a host or refusing that. It also says that an error already shown keeps the old name until the next attempt
  (R-SD8RV). The spec-compliance review found that neither addition weakens what you approved. Smaller rules behind
  these changed too, without needing your approval.

## Open questions and possible follow-ups

None of these needs an answer now.

- **Slow sign-ins at the end of setup or Update.** The last step waits 30 seconds for Farhelm on the host to answer. A
  rule says that this time starts once sign-in has finished, but it starts when the sign-in question closes. If SSH is
  slow after your answer, less of it is left, and the run can fail although the host is fine (R-SWJ9D). Left over
  because it was so before this plan, and none of the ten findings is about it.
- **A setup that finds Farhelm already running on a Tailscale host** doesn't check that the connection for sessions
  reached the same machine. If the name moved in between, setup still ends as completed. Usually the host itself then
  shows that it reached another installation, because setup recorded which one it found, and asks whether to adopt it.
  But if the Farhelm it found speaks another protocol version or reports no identity, nothing was recorded, and the host
  can end up on the other machine without a word. Nothing is installed on either. The rule you approved doesn't mention
  this exception (R-HG9BC). Left over because the plan covers only work that changes the machine.
- **The advice about the sessions connection gets an old ending.** Every failed step of a setup or Update starts with a
  step number and ends with "rerun provisioning to continue", which names no button. So the new sentence that says to
  choose **Retry** is followed by those words. Left over because those added words are older than this plan, apply to
  all such failures, and already have their own entry in the review feedback queue
  (`failed-setup-text-doubled-and-coded.md`).
- **One older message names a container host by a number.** If deleting a recipe can't clean up its images on a
  container host, the error names that host by Farhelm's internal number, not by its name or alias. Left over because it
  is older than this plan, shows no address, and the host may no longer be in the list then, so it needs its own small
  decision about what to say.
- **Docs pages.** Two pages list what SSH can ask during sign-in and don't have Tailscale's browser check. Both also say
  that an alias replaces the address everywhere except in the host's details. Left over because plans don't edit docs
  pages; the next docs refresh should.

## The PRs

- [#6334](https://github.com/scode/farhelm/pull/6334/changes): a failed or waiting sign-in says why, and a late answer
  gets time to work.
- [#6335](https://github.com/scode/farhelm/pull/6335/changes): hosts with SSH config made for a tunnel connect.
- [#6345](https://github.com/scode/farhelm/pull/6345/changes): jump hosts work whatever the shell does to `PATH`.
- [#6346](https://github.com/scode/farhelm/pull/6346/changes): Tailscale's browser check is shown.
- [#6347](https://github.com/scode/farhelm/pull/6347/changes): setup and Update stay on the Tailscale machine that was
  checked.
- [#6348](https://github.com/scode/farhelm/pull/6348/changes): a new host with its own alias can be added.
- [#6349](https://github.com/scode/farhelm/pull/6349/changes): Farhelm's own errors name a host by its alias.
- [#6350](https://github.com/scode/farhelm/pull/6350/changes): a test that a failed upload still names the session
  limit.

## Checks run, reused and skipped

Run in this round, on top of main as of 2026-12-25. The app's tests and the reference pictures ran before the last small
changes, the others on the PRs as they are now:

- The helm's unit tests, `cargo nextest run -p farhelm-helm --lib`: 2514 passed, 2 skipped (recorder run
  `74f869cf-8a6f-4b42-bece-690568b62960`). The two skipped ones need a real remote Mac. An earlier run this round
  (`bee6ac2e-e292-4a36-ab9b-b0e6c1a7efeb`) didn't compile: a test that had reached main meanwhile used a function this
  plan changed. That is fixed in #6349.
- Three of those tests need a built Farhelm program. The machine they ran on had none, so they returned at once without
  testing anything, although they count as passed above. They were run again with one, and passed
  (`657f08e1-77f2-4f0f-b479-58151d8a8adf`). One sets up and updates a host over real SSH to the same machine while a
  session keeps running, one does so without SSH, and one stops a running terminal at uninstall.
- The desktop app's tests of sign-in and hosts, `cargo nextest run -p farhelm-gui` with a filter on those two names: 497
  passed (`2607e62e-a653-477b-9469-d4f1936a1ea8`). After it and the picture check below, only a test, two release notes
  and one message changed: the one about another unfinished SSH sign-in, which now says "to the same machine". No
  picture shows that message.
- `cargo clippy` with warnings as errors for the command line, protocol, helm and app crates, `cargo fmt`,
  `scripts/check-test-sleeps.py`, `scripts/spec-for check` and `releasing/check-changelog.py format`: all clean.
- All reference pictures of the app compared, `scripts/check-gui-goldens.py`, not run through the recorder: every one
  matches. The only new pictures are the two, light and dark, of the dialog with the browser-check link, which were
  looked at when they were added.

Reused from before the move: parts of each PR's fix were switched off, to see its tests fail. Every one of those tests
failed, as it should (`28f495f3-ec50-4c8e-8171-3f0f0eba8e6c` and `17cfa506-c76d-4e0e-8c5d-6f2557ee8ed6` are the last of
these runs). The move changed neither those fixes nor their tests, apart from the reworded sentences.

Skipped:

- A sign-in to a real Tailscale host that wants a browser check, and a setup over real Tailscale. The plan asked for
  tests with stand-ins for `ssh` and Tailscale, and a real check needs a network set up to ask for one.
- Trying the dialog by hand on a Mac. The tests press the real buttons and keys in the app's own test window.
- The check that sets up and updates a CentOS container over real SSH (`scripts/test-provision-centos.sh`). The setup
  test over real SSH named above runs the same code of this plan. What the CentOS check adds is a host with another
  Linux distribution, which nothing here depends on. It is one of the release checks, so it runs before the next
  release.
- The desktop app's end-to-end run (`scripts/gui-e2e-smoke.py`), which presses **Update**, **Re-run** and **Uninstall**
  on stand-in hosts. This plan changes nothing about those buttons, only messages and one more kind of sign-in question,
  which the app's own tests cover.
- The installer tests, because the plan doesn't touch the installer.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found four things a user could have noticed, and
  all are fixed. The app could give up on a setup sign-in just before the helm had its result. A host that keeps sending
  links could have held a sign-in open for good. When the machine reached by the sessions connection refused it, the
  message blamed the machine that had been checked. And the release note of the alias fix claimed more than it does for
  containers. The other findings were about tests, comments and wording. All were taken. The fixes were tested, but not
  sent through another code review.
- One more such review looked at what the move to the newer main changed. It found the test that didn't compile and a
  release note that still described an old message. Both are fixed.
- The spec-compliance review of the whole stack was run again after the move and the rewording, and found nothing to
  correct. After it, only that test, that message and the two release notes changed. They were checked without another
  review. The earlier reviews of single PRs had asked for small corrections of rule texts and of which rules apply to
  which module; all were made. No finding needed a decision from you.
- The review of on-screen wording was run by the landing monitor on `gemini-4-neon` at high effort, over all eight PRs
  as they were before the move. All six findings were taken: the message about another unfinished sign-in, the two about
  a Tailscale host that changed before setup or Update, the one about the connection for sessions, the start of the
  error when Tailscale access can't be prepared, and the one about a character in the path of Farhelm's state folder
  that SSH can't handle. One differs from the suggested words: the message about another sign-in says "to the same
  machine" instead of "to this host", because that sign-in can belong to another entry in the list. The review wasn't
  run again for that, since the answer had set this condition.
