# Uninstalling tells the truth and says what stays

## What this was about

Uninstalling Farhelm, from the computer you sit at (`farhelm uninstall`) or from a remote host (the host's menu in the
app), could say something untrue, give advice that can't work, or leave something behind without a word. Ten review
findings described such cases:

- **"Uninstall is incomplete" although nothing had been removed.** A refusal before the first removal step said so.
- **"Opening Farhelm starts it again" when the app was half gone.** The advice came after a removal that failed partway.
- **A second background service that didn't stop.** The refusal didn't say that the first one had already stopped.
- **A command that couldn't be pasted** when the path has accents: the `lsof` line that shows which program still uses
  Farhelm.
- **Kept data folders that weren't named.**
- **Advice to rerun an installer that refuses Linux.**
- **Hooks left in Grok and Antigravity.** If you let Farhelm set up its hooks in those agents, they stayed after an
  uninstall and kept calling a program that was gone. Nothing said where they are.
- **Errors in an agent's terminal** while Farhelm on a Mac was being uninstalled or replaced.
- **The wrong background service.** If a host's account also ran a second Farhelm, started by hand, and the app was
  connected to that one, uninstall could stop the host's own service without having checked its sessions, and leave the
  other one running from deleted files. This was found by reading the code, not by seeing it happen.
- **Tunnels that stayed open.** After uninstalling a host, the local ports of its tunnels stayed open on your computer.

On 2026-12-24 you decided to fix eight of them; for the messages, with the smallest correction that makes each one true.
The other two (the `lsof` command and the second service that didn't stop) were recorded without asking you, because
existing rules already required the behavior. You approved the new wording of the four rules about what uninstall keeps,
when uninstalling a host is refused, and its tunnels. The other rule texts follow from those decisions. One of them
wasn't in the plan: the rule for a Mac that is only a host (R-MD97T), changed together with its advice. You also
accepted that uninstall doesn't mention a Grok hook file in a custom Grok folder that only Farhelm's service knew about.
All ten findings are settled.

## Things you should know

- **Hook files are named, not deleted.** Another Farhelm on the same account may have written them. The message says
  which file or folder to delete.
- **Uninstalling a host now refuses when its service uses another data folder than the Farhelm the app is connected to,
  or when Farhelm can't tell.** The message names the data folders it knows and points to Remove, which takes the host
  off the list and changes nothing on it. A service file somebody wrote by hand without a data folder is refused too.
  Farhelm's own service files always name one.
- **One narrow gap stays, as you approved.** If the app is connected to a Farhelm started by hand, and the host's own
  service is just failing to start because that one already uses its data folder, the two can't be told apart for a
  moment. Uninstall can then go ahead and leave the Farhelm started by hand running from deleted files.
- **No uninstall of a real host was tried as a whole, Mac or Linux.** On a Mac, reading the service's data folder was
  checked for real: the landing monitor ran this plan's check script, which reads the folder of a throwaway background
  job, on two of GitHub's hosted Macs, macOS 15.8.3 and 26.7.3, and it passed on both. On Linux, the tests use a
  stand-in for the service manager.
- **This plan stopped once with two questions,** that Mac check and the review of on-screen wording. The landing monitor
  answered both on your behalf by running them, so nothing was waived.
- **On a Mac that is only a host,** `farhelm uninstall` in a session now points to the host's menu in the app. This case
  was added to one of the findings after you had decided it, and is settled with it.
- **On a Mac, agent hooks are silent while Farhelm is being removed or replaced, but not afterwards.** Once Farhelm is
  gone, an agent that is still running can still show an error, because the program its hooks call no longer exists. An
  existing installation gets the change with its next update. Antigravity still gets the empty answer it expects. Other
  commands still say why they didn't run.
- **Checkout folders and other custom data locations are still not named.** The preview says that custom locations stay
  untouched.

## Open questions and possible follow-ups

None of these needs an answer now.

- **The question the app asks before it sets up the Grok and Antigravity hooks** says that they quietly do nothing
  outside Farhelm. That stops being true once Farhelm is uninstalled. Left over because it was added to the finding
  after your decision, and there are two ways to fix it: say in the question that the hooks need Farhelm and should be
  deleted with it, or make the hooks end quietly when Farhelm is gone. It stays in the review feedback queue.
- **Advice in a sandbox or container host.** If `farhelm uninstall` is run there, its advice names the host's menu, and
  that menu has no Uninstall for these hosts. Left over because the plan prescribes this wording, and a sandbox or
  container is normally deleted as a whole rather than uninstalled.
- **Three older refusals of `farhelm uninstall` on a Mac** say that nothing was removed, but not to fix the problem and
  run uninstall again: when the app can't be opened, when the installation can't be checked again after you confirmed,
  and when the record of a background service can't be read. Left over because they were so before this plan, none of
  the ten findings is about them, and new wording would have needed another wording review.
- **Docs pages.** The pages about uninstalling don't name the data folders and hook files, and the page about tunnels
  doesn't say that removing or uninstalling a host closes them. Left over because plans don't edit docs pages. Notes for
  the next docs refresh are in place.

## The PRs

- [#6384](https://github.com/scode/farhelm/pull/6384/changes): a stopped or failed uninstall says what really happened.
- [#6386](https://github.com/scode/farhelm/pull/6386/changes): the printed commands, the kept folders and the Linux
  advice are usable.
- [#6387](https://github.com/scode/farhelm/pull/6387/changes): both uninstalls name the agent hooks they leave.
- [#6388](https://github.com/scode/farhelm/pull/6388/changes): agent hooks stay quiet while a Mac installation is
  replaced.
- [#6389](https://github.com/scode/farhelm/pull/6389/changes): a host is uninstalled only when its service is the
  connected one.
- [#6390](https://github.com/scode/farhelm/pull/6390/changes): uninstalling a host closes its tunnels.

## Checks run, reused and skipped

Run at the finished stack, and passed:

- The helm's tests of setup, uninstall, hosts, tunnels, configuration and environments,
  `cargo nextest run -p farhelm-helm --lib` with a filter on those names: 1074 passed (recorder run
  `f86f5d2d-9c23-4fc1-841c-0b532529d018`).
- The tests of `farhelm uninstall` and of the Mac forwarder in `cargo nextest run -p farhelm --bins`: 62 passed
  (`f732d8c0-c2ee-46ec-9eb3-0c81a27a9968`), and again with Rust backtraces on, as in CI
  (`a6c630d6-7433-400d-a253-2cf52e3e23b3`). The forwarder's process tests, `--test version_lock_forwarder`: 6 passed
  (`502cdf20-efcc-4195-8ecf-58305c39d783`).
- The installer's test script, `scripts/test-install-sh.sh`: 579 checks passed (`65dccbba-602c-440c-8b37-c884b6d50605`).
- `cargo clippy` with warnings as errors for the command line, protocol, supervisor and helm crates, `cargo fmt`,
  `scripts/check-test-sleeps.py`, `scripts/check-crate-layering.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check` and the release notes' format check.

Run just before that and reused, because the finished stack differs from what they covered only in three code comments,
and passed:

- The protocol tests, at commit `70ae343b` (423 passed, `5e374001-8ac1-4872-83b5-9c0d72251163`). One more is skipped by
  design: it doesn't test anything, but rewrites sample files when asked.
- The supervisor's tests of its agents, at the same commit (150, `5ea40fcf-d7bb-423c-92ea-8f128624f9c0`).
- The app's tests of its uninstall dialog, at the same commit (15, `49c22461-2905-4cc3-8ada-a99926ff743b`).
- A render of all the app's reference pictures, at commit `63a5e4b9`, before the list of pictures was updated with the
  two new ones (`212c77dd-dfb9-4e2b-ab55-60359242c3f5`). Only the uninstall question changed, light and dark, and only
  in the reworded sentence. The two new pictures are published.

Before the wording changes, parts of each fix were also switched off, 23 in all, to see its tests fail. All of them did.

Skipped:

- `scripts/test-uninstall.py`, which runs a real uninstall in a throwaway home folder, because it needs a Mac.
- The test against a real remote Mac (`remote_macos_setup_update_crash_recovery_and_uninstall`), which needs a Mac
  handed to it. It now also checks the reading of the data folder.
- The app's other tests and the browser tests, because no code of the app's window changed, only one sentence it shows.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found two things a user could have noticed, and
  both are fixed. When the second of two background services didn't stop, the new sentence told you to open Farhelm to
  start the first one again, which usually reaches the other one; it now names the data folder. And the release note
  about agent hooks promised silence for longer than the change gives it. One more finding is the advice for sandboxes
  and containers above. The rest were about tests, comments and wording, and were taken.
- The spec-compliance reviews of the PRs found two pieces of advice that didn't work, and both are fixed: one refusal
  didn't say how to go on, and the advice on a Mac that is only a host sent you to a menu entry that is refused while
  that Mac also has Farhelm.app. Otherwise they asked for small corrections of rule texts, of a comment and of which
  rules apply to which module. Where that brought in new rules, a second review of the change was clean. A review of the
  whole stack was clean. It ran before the stack was moved to a newer main and before the wording changes below, which
  got a review of their own. No finding needed a decision from you.
- The review of on-screen wording was run by the landing monitor on `gemini-4-neon` at high effort, because Antigravity
  is signed out where I work. It made 15 findings, mostly about chained half-sentences, and all were taken, two of them
  with a change. The message after an uninstall now says "There was no data folder in the standard locations", not that
  none exists, because on a Mac uninstalling can itself create an empty one. And the refusal shown when Farhelm can't
  tell which data folder the service uses doesn't advise waiting a moment, because for a service file that names no
  folder waiting never helps.
- A fresh reviewer then read that wording change. It found a test that would have failed where Rust backtraces are
  switched on, as in CI, and a reference picture of the app that still had an old sentence. Both are fixed. A second
  spec-compliance review, of this change and the rules it brought in, was clean. After it I corrected three comments.
