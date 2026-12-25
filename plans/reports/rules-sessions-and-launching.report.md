### What this was about

Fourteen review findings said that Farhelm's written rules about launching, restarting, deleting and listing sessions no
longer matched the app, contradicted each other, or left out a gap you had accepted. On 2026-12-24 you decided to accept
five gaps and write down why, and to correct the other nine rules. This plan does both. The app behaves exactly as
before: only rule texts, their history, comments, one test check and test descriptions changed.

### Things you should know

**The gaps the rules now accept, with the reasons**

- **A folder can end up on another machine.** The launcher ties a folder to its machine when it comes from a host's
  history, from a template that names the host, or, in New, from the open session. A Clone's own folder, one you browsed
  to or typed, and one from a template that names no host aren't tied. If the host's entry comes to mean another machine
  while the launcher is open, Launch uses the same path there, if it exists. The rules for New's preselected host now
  say the same: once New is open, it follows its host entry. The reason: accepting a new machine keeps the entry one and
  the same host.
- **Words after a bare `--` in Custom flags are sent again on every Restart.** The reason: they are your own words, and
  Farhelm passes them on without interpreting them. Nobody tried what each agent does with them then, so the rule says
  only that an agent may take them as a new message or refuse to resume.
- **Restart can stop the agent and then refuse.** That happens if the agent switched conversations while Restart ran.
  Pressing Restart again resumes the new conversation. If the agent had not saved it yet, there is no Restart on offer,
  except for Claude, which then starts afresh. The reason: checking once more just before the stop would only make the
  gap smaller.
- **A new Grok conversation can be ignored after the computer's clock was set back.** Restart then resumes the earlier
  one, and nothing says so, until Grok starts or loads a conversation with a later time. The reason: going by the order
  in which reports arrive would risk accepting late ones.
- **A tab opened while a question about closing tabs is on screen, such as Delete's, closes with the others.** The
  reason: you can't type into a tab while the question holds the keyboard. There may be a narrow exception; see the
  follow-ups.

**An accepted gap in what your answer covers lasts longer than the rule said**

- Suppose a question to stop or delete several sessions, or the Replace with launcher, is open, and an agent that
  Farhelm runs directly, without a terminal, fails again with the same words. Your answer then also covers the newer
  failure, so a session can be stopped, deleted or replaced although you weren't shown that it failed again. The rule
  said that this lasts one frame. It really starts one frame after the new failure and lasts as long as the question or
  launcher stays open. The app always did this.

**One principle for settings**

- A control may show your new choice while it is being saved, and that choice applies nowhere else until it is saved.
  The exceptions are layout: the sidebar's width, the terminal's text size, the list's Compact view, collapsed groups
  and the expanded host list. The app applies these at once on purpose.

**Where the final texts differ from the plan**

- **Restart that refuses after stopping the agent (R-BPTZ2).** The text you approved said that Restart also refuses when
  Farhelm changes what it recorded for the same conversation. Since then another plan landed that makes one such change
  harmless: when only the form in which the same Claude conversation is stored changes, Restart goes on. I added that
  exception, because the two rules would otherwise contradict each other. What you accepted is unchanged.
- **Restart with, when Claude saved nothing (R-KFY26).** Restart with then runs the new launch's start command, not the
  old one's. The rule had lost that sentence. I reworded it to fit a paragraph that the other plan had rewritten.
- **New's preselected host, in a second place (R-4B1P8).** The plan listed this technical rule as one to keep. It
  repeated the old promise about New's host, so it now says, as your approved text does, that the check is made when New
  opens.

One finding, about "Pick" instead of "Choose" in a quoted message, was already fixed by an earlier plan. Only its
bookkeeping was left.

### Open questions and possible follow-ups

- **The reason for the late tab may not hold in one case.** Suppose you press Replace on a session with open tabs, agree
  to close them, and the host then asks about YOLO. That second question seems to leave the keyboard free. A tab opened
  at that moment could be typed into and would still close when you answer. Two reviewers found this by reading the
  code, and nobody tried it. I left it because you approved this exact sentence, and because closing the hole would
  change the app, which this plan doesn't do. I recommend a small fix that lets the YOLO question hold the keyboard too.
- **One piece of advice has no test.** When an agent in a session made by an old Farhelm version runs
  `farhelm spawn --inherit-agent`, Farhelm refuses and advises starting the new session with its own command. The test
  checks the refusal, not the advice. I left it because the plan asked only for a test of the advice that
  `farhelm agent clone` gives, and this one is in another component, whose rules would all have needed a review for one
  line.
- **Pressing Enter on the launcher's real Agent or Command tab has no test.** Only the shared tab strip's behavior is
  tested. I left it because it is a new test for something this plan didn't change.

### The PRs

Each one only corrects rules, and comments that repeat them:

- #6638: which launch folders stay tied to their machine.
- #6639: Duplicate in the Templates editor counts as inside the editor, for where the keyboard goes afterwards.
- #6640: the launcher's tabs are the shared tab strip.
- #6641: words after a bare `--` are sent again on Restart.
- #6642: the two accepted Restart gaps, what Restart with runs when Claude saved nothing, and what follows when a Delete
  in a sandbox or container answers that it is still deleting.
- #6643: which advice each refusal gives for a session from an old Farhelm version. An agent that asked for a copy is
  pointed only to Clone, since Replace with would delete the original. This PR also has the one changed test check.
- #6644: a refused Replace may or may not have made its new session already, and how long the accepted gap above lasts.
- #6645: why a tab opened after a question closes with it.
- #6646: the principle for settings that are being saved.
- #6647: a session list that was cut says "list truncated", as the rules now quote. They also no longer promise a
  warning about an unsupported filter: today's app applies the list's filters or refuses the request.

### Checks

Run now:

- `cargo nextest run --locked -p farhelm-helm --lib -E 'test(clone_of_a_legacy_source_is_refused_with_a_remedy)'`, the
  one test whose check changed: passed, run `8e35816a-57c6-4681-844b-f69e2e8051fe`. Afterwards only comments changed in
  that crate.
- `python3 -B scripts/spec-for check`: no errors, and the same warnings as before the plan.
- `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python -B scripts/check-test-sleeps.py` and `cargo fmt --all --check`: no errors.
- `dprint check`: complains only about files that main already has unformatted.

Skipped, with the reason:

- All other tests, and clippy: apart from that test, only documents and comments changed.
- The user-facing text review: no words on screen changed.

### Reviews

- **Code review** (Opus, high effort), once per PR. Its one real finding was the contradiction about how Claude
  conversations are stored, above. The rest were inexact comments, missing test references and a commit message that
  claimed too much. All are fixed.
- **Spec-compliance review**, once per PR and then on the whole stack. Per PR it asked for one fix, in #6638: the rule
  about New's preselected host, named above. A limited second review of that fix asked for one more entry in the list
  that says which rules apply to which code, and a third found nothing further. The other nine PRs were clean, and so
  was the whole stack. After it, only links to the PRs were added to the record of settled findings.
