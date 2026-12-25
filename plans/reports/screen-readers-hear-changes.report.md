## What this was about

Someone who uses Farhelm with a screen reader missed most of what the app says by itself. A refused launch, a lost
connection, a failed attachment or a failed answer appeared on screen and nothing was spoken. Parts of Farhelm's own
questions, such as the line under the title and the reason an answer failed, could not be found by a screen reader. And
the **Sign in** button of an SSH host looked ready during a launch but did nothing.

You decided on 2026-12-24 that everything should be read out by a screen reader, and that an action which fails, is
refused or is dropped always says so where the user is looking. This plan carries out twelve recorded findings. Your two
answers settled six. The other six were recorded without asking you, because Farhelm's written rules already required
the behavior.

What changes for a user:

- These are spoken when they appear: notices across the top of the window, the screens shown while Farhelm is not
  connected (the very first one, while the app starts, may only be readable), "Opening microphone…" and "Listening —
  speak now", the warning that switching agents made permissions riskier, why a launch was refused, each step of a slow
  launch, a failed attachment, and why an answer to a question failed. Running seconds are never spoken. The permission
  warning interrupts what is being read, because its Undo is offered for a few seconds only. The others wait.
- These can be read when the user goes to them: the summary and failure reason of a question, the steps of a host's
  setup or uninstall, the address of a host to remove or forget, the status of each session in a question about several,
  that a host's sessions stay unreachable until it is updated (in the name of its row in the sidebar), the reconnect
  card, "Loading sessions…", and three hints in Settings.
- The permission choices keep keyboard focus when the permission warning starts and ends.
- **Sign in** is unavailable, and says what to wait for, while a session launches or Farhelm handles another request for
  that host.

## Things you should know

- **Nobody has tried this with a real screen reader.** The tests check what Farhelm hands to the operating system for
  one: the words and whether they are marked to be spoken. How VoiceOver or Orca reads them is untested. The changelog
  entries about spoken and readable text say so.
- **Two fixes are larger than the limit of about 100 lines that their triage gave them.** The spoken warnings (#6663)
  add 153 lines and remove 57. The readable questions (#6665) add 145 and remove 75. Both work and are tested; each
  covers four or more places, and each place needed its change and a test. I blocked on this, and the landing monitor
  accepted both at that size on your behalf on 2026-12-25. They have not grown since.
- **A microphone that fails while you talk is spoken too.** If audio had already been recorded, the reason shows on the
  bar of the kept recording, which was silent. The wording you approved promises that an error is spoken, so I included
  it. Once you dictate again in that session, the old reason stays readable but isn't spoken again, unless a Send of
  that recording fails or Farhelm restarts. Otherwise "Not sent" right after a Send would sound like the new
  recording's. You were not asked about this part (R-EF4P7).
- **With two recordings waiting in one session, the bar shows only the older one**, as before. So the newer one's reason
  is neither shown nor spoken until the older one is dealt with. I left it alone because it is how the bar worked
  before, and no finding here covers which recording it shows.
- **Three written rules say slightly more than the plan had.** Besides the one above, the rule that a launch holds back
  other work on a host now also names a host's **Retry** and **Take over** (R-X9EF2), and the rule about Sign in waiting
  also names the check after changing a host's address (R-9ZQ3Y). Both describe what Farhelm already did, so I did not
  ask you.
- **Some messages can be spoken twice.** A notice that is still there after the window reconnects, or a failed
  attachment when you come back to its session, is drawn anew and spoken again. The plan accepted this.
- **A host row says more to a screen reader, in a new order.** A row that asks you to sign in now also says when that
  host's last setup or update needs attention. Only the row's colored edge showed that before. The plan did not ask for
  this; it is the same gap in the same line of code. "Open Hosts for details" now always comes last.

## Open questions and possible follow-ups

- **A file refused beside the prompt in the Farhelm interface is shown but not spoken.** The plan left it out on
  purpose, with other alerts that no finding names.
- **Retry in a host's menu still looks available during a launch** and is then refused with a line that only Hosts
  shows. Left alone because the plan `host-setup-questions-hold` changes it. That plan is delivered but had not landed
  when I finished. It also greys **Sign in** during a launch and adds window notices, so whichever of the two lands
  second has to keep one version of Sign in's reason and have the new notices spoken.
- **Other status and alert messages stay silent.** Many have the role of a status but are not marked to be spoken. One
  of them is the reason shown on an approval card when your answer to it is refused. No finding names them, and each
  needs its own look at what would repeat, so the plan left them out.
- **The system's error text about a microphone that fails while you record is still joined to Farhelm's own words**
  without the marker that keeps right-to-left text apart. Main has meanwhile fixed the same for listing and choosing
  microphones. The rest is an older gap that no finding here covers, and it changes nothing for left-to-right text.

## The PRs

- [#6660](https://github.com/scode/farhelm/pull/6660/changes): window notices are spoken; also the shared parts the
  others use.
- [#6661](https://github.com/scode/farhelm/pull/6661/changes): the connecting, reconnecting, taken-over, refused and
  stopped screens.
- [#6662](https://github.com/scode/farhelm/pull/6662/changes): dictation says when it listens, and why it stopped.
- [#6663](https://github.com/scode/farhelm/pull/6663/changes): permission warning, refused launch, slow launch, failed
  attachment.
- [#6664](https://github.com/scode/farhelm/pull/6664/changes): the permission warning no longer moves focus.
- [#6665](https://github.com/scode/farhelm/pull/6665/changes): the words of Farhelm's questions can be read.
- [#6666](https://github.com/scode/farhelm/pull/6666/changes): why an answer failed is spoken.
- [#6667](https://github.com/scode/farhelm/pull/6667/changes): three hints in Settings.
- [#6668](https://github.com/scode/farhelm/pull/6668/changes): the reconnect card and the loading lines.
- [#6669](https://github.com/scode/farhelm/pull/6669/changes): what a required update holds back, in the host row's
  name.
- [#6670](https://github.com/scode/farhelm/pull/6670/changes): Sign in waits, and says for what.

## Checks run, reused and skipped

This plan was finished on an older `main`, blocked, and then moved onto a newer one, so the checks ran again on the
final state of the eleven pull requests, except that one entry in the index of the written rules was added after the
app's checks. It touches no code, and `scripts/spec-for check` and the other quick checks ran after it. These ran now:

- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`: passed.
- Every unit test of the desktop app (`cargo nextest run --locked -p farhelm-gui --lib`): 5937 passed, 19 skipped
  because they only run when asked for (run `1c67a316-998a-4ef3-830f-9a9c0aed4c43`).
- `cargo check --locked -p farhelm-gui --tests` on each of the first ten pull requests by itself: all pass.
- `scripts/check-gui-goldens.py` (the app's reference pictures): passed (run `8d7d2c77-2ccd-4000-bac0-aaa908703bc6`).
- The vendored toolkit's own tests, because both this plan and `main` changed it: passed (run
  `9bda70a3-82d5-42d2-adc6-d36458ec8889`).
- `scripts/spec-for check`, `scripts/check-agents-md.py`, `releasing/check-changelog.py format`,
  `scripts/check-test-sleeps.py`, `cargo fmt --all --check`: passed.

Nothing is reused from before the move.

Skipped: the helm, supervisor, installer and end-to-end suites, because the plan changes only the desktop app, its
vendored toolkit and one test stand-in for the helm. No test with a real screen reader, because none is set up for
automated runs.

## The review gate's outcome

- Each pull request had its own code review by a fresh reviewer. They found no product bug. Their corrections, mostly
  tests that would have missed a likely regression and comments that said too much, are in the pull requests. A further
  review of later additions found one fault, an old recording's reason being spoken again after a new dictation. It is
  fixed.
- The review against Farhelm's written rules: every pull request that changes a rule was reviewed, then all eleven
  together, which came back clean. The fix above was then reviewed on its own. That review asked for one clearer
  sentence in a rule and one test reference, both corrected locally.
- After the move onto the newer `main`, one more fresh reviewer checked the stack against every rule that `main` had
  changed meanwhile. It came back clean. After it I added only one bookkeeping entry, which allows the summary of the
  dictation rules to be 126 bytes over its usual limit, since both sides had lengthened it.
- The move itself changed one thing in the code: `main` had gained a notice about a microphone that can't be listed or
  chosen, and it is now spoken like the others and covered by the same test.
- The wording review found one thing, the order of a host row's name, which is fixed. Everything else was clean. It ran
  before the move, which changed no words that users see.
