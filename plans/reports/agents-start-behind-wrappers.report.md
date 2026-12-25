## What this was about

Twelve findings from code reviews, none reported by a user, about agents and terminal programs that run behind something
else: `sudo`, a wrapper program, a power loss, or a Farhelm background service (the supervisor) that was down for a
while. In each one Farhelm either claimed something that wasn't true, lost something, or gave advice that didn't help.
You settled them on 2026-12-24 with "Fix all", "Close them all", "Refuse that flag with an explanation" and "Fix them
all". You also accepted two gaps. Once a session's terminal is gone, Farhelm discards a conversation report that it
can't match to the session's last start, and Restart then resumes the conversation it knew before. That concerns
sessions from the time Farhelm used tmux, and rare reports whose record of parent processes was cut short. And on Linux
hosts that hide other users' processes, `sudo` programs are still missed. All twelve are fixed:

- **Restart could bring back an older conversation.** An agent switched conversations while the background service was
  down, and its terminal was gone when the service came back, for example after a reboot. The report of the switch then
  waited forever, was tried about ten times a second, and made **Replace** of several sessions refuse. Now it is
  recorded, and Restart resumes that conversation. Reports that have to wait are tried less and less often, in the end
  once or twice every two seconds. While one waits, a new report of another session can also be picked up to two seconds
  late.
- **Starting after a crash took about three seconds longer for every open tab,** so the app could give up waiting. The
  leftovers of all tabs are now removed together.
- **Stop, Restart, Delete and closing a tab reported success while a program under `sudo` still ran.** Without a systemd
  scope, which is every session on a Mac and a few old ones on Linux, Farhelm skipped other users' processes and
  everything below them. Now it follows them, and the action fails if one is still running at the end.
- **A damaged Pi or OMP add-on file was never repaired.** After a power loss the file could be empty or cut short. From
  then on Pi and OMP ran without Farhelm's instructions, and Restart couldn't resume their conversations. Farhelm now
  writes such a file again at the next launch, and saves it more safely.
- **A Codex wrapper that asks for a password failed with advice that didn't help.** The error now says why, and names a
  custom command as the way out.
- **A Codex wrapper that failed that check could leave a background program running.** It is now ended too.
- **Memory pressure could end every session on a Linux host at once.** Farhelm's service now asks systemd not to pick
  it.
- **OMP silently dropped a user's `--append-system-prompt`** given in Custom permission flags, because OMP keeps only
  the last one and Farhelm passes its own. The option is now refused with an explanation.
- **Codex's `--no-daemon` and `--dangerously-bypass-hook-trust`** in Custom permission flags reached Codex twice. They
  are refused too.
- **An ended Grok Build 2.x session said that Farhelm never captured its conversation,** though it may have, and only
  the check of the saved records had failed. It now says "Farhelm couldn't find a saved conversation to resume for this
  Grok Build 2.x session".
- **The app told users of an old Grok choice to use `--agent grok-build`,** which nobody can type there. It now says
  "Choose Grok Build 2.x instead." Agents that pass `--agent grok` on the command line still get the option to use.
- **Restart with… asked for a "conversation ID"** when the field on screen was a session file (Pi, OMP) or a session ID
  (Goose). It now uses the field's name.

## Things you should know

- **Some actions that used to "succeed" now fail.** That is what you decided, but people will notice it, mostly on a
  Mac. The message is: "process 123 runs as another user, for example through sudo, so Farhelm can't stop it. End it in
  a terminal on that host, then try again." An agent that is itself started through `sudo` has to be ended by hand
  before Stop or Restart works. If the Delete within a Replace fails this way, both the new and the old session are
  there. On Linux it concerns only sessions and tabs that an earlier release started without a systemd scope.
- **Trying again can report success although the program still runs.** After the first attempt has ended what started
  the `sudo` program, Farhelm no longer finds it, unless it is the session's or tab's own first process. The rule says
  so (R-VWAAM), and the changelog entry says it without the exception. In practice, a second Restart can start the agent
  while the old program still runs.
- **After a Delete that fails this way, the session is still listed but its terminal is gone.** Delete ends the terminal
  first, because that usually ends the `sudo` program too, and then waits up to 5 seconds. The plan asked for the
  shorter wait of 2 seconds. I made it longer, because the closing terminal is the first signal such a program gets, and
  2 seconds would fail Deletes of programs that are just ending.
- **One warning can be missing.** If Podman can't confirm that a session's container is gone and a `sudo` program
  survives as well, the failed Delete names only the program. Both at once should be rare, so I left it.
- **A Codex launch behind such a wrapper could hang without end.** I found this during the work: Farhelm waited for
  `sudo`, which it can't kill, without a limit. The launch now fails after at most 32 seconds. The error then says that
  Farhelm "stopped the check, but could not end the program, which may still be running", and goes on with the same
  advice. So the plan's goal that such a check leaves nothing running doesn't hold for a program of another user. The
  rule now says so (R-JNRYZ).
- **The memory-pressure setting is a request, and nobody has seen it work.** systemd can still pick the service when
  nothing else is left, and it ignores the setting when it acts on swap use. I didn't check which distributions turn
  this on. Existing hosts get the setting with their next Farhelm update. On a Linux desktop where the app starts the
  service itself, it doesn't apply; the plan left that out.
- **The three options are refused whatever the settings are,** so also on a host where Farhelm's agent instructions or
  conversation tracking are off. There a user's `--append-system-prompt` did reach OMP until now, so those users lose
  something that worked. The message tells them to put the instructions in the first message instead. Sessions that
  already use one still restart. Clone, Replace with…, Restart with…, templates and recent setups that hold one are
  refused until it is removed. I didn't check whether Codex refuses an option given twice, and no text claims it does.
- **A start after a crash with open tabs is still slow, but it no longer takes three seconds more for every tab.** Added
  up from the code, the waits come to roughly 20 seconds, and the app gives up after 35. Nobody measured it. Each
  further 16 or so leftover sockets still add about three seconds, so a very large number of tabs could still be too
  many.
- **A program under `sudo` that keeps starting others** can't be held still while Farhelm looks. Normally the action
  names the program, and Delete still ends the terminal first. If every process Farhelm knew of has ended by then, but
  new ones kept appearing, the action fails with a more technical message, and Delete fails before it ends the terminal.
  Something the program starts after the last look isn't named and can keep running.
- **Rules that differ from what you approved, or were not on the plan's list:**
  - The rule on unconfirmed cleanup (R-VWAAM) got an exception in its last sentence: a second attempt does find the
    program if it is the session's or tab's own first process.
  - The rule on the Codex check (R-JNRYZ) got the limit described above, for a program that Farhelm can't kill.
  - The rule that a report made before its session is fully registered waits for the next pass (R-RJK57) described the
    old behavior. I corrected it and moved it to the file about conversation reports. The queued plan
    `rules-reach-their-code` wants to move it from its old place to a different file. Its executor will find it in the
    new place, and has to take it from there or settle that it stays.
  - Seven of the lists that say which rules and modules a file depends on lacked an entry, which I added. Two of those
    gaps were older than this work. None of this changes what you decided.

## Open questions and possible follow-ups

Nothing here needs a decision from you.

- **Linux hosts that hide other users' processes (`hidepid`) still miss `sudo` programs** in sessions without a systemd
  scope. You accepted that. It is now named in the rules as an accepted gap (R-TC54G), and so is the discarding of
  reports that nothing ties to a start (R-6HGQG).
- **Nobody tried any of this with a real `sudo`, on a Mac, or against a real memory shortage.** The tests can't run
  `sudo`, so they use injected answers for processes that Farhelm may not signal. I left that to you or a later test
  run, because this session has no Mac and no account to switch to. To see the new message on your Mac, use a program
  that outlives its terminal: for example, run `sudo -v` and then `sudo nohup sleep 600 >/dev/null 2>&1 &` in a tab, and
  stop the session. I haven't tried this. A plain `sudo sleep 600` in the foreground normally ends with the tab, so
  there Stop should just succeed.
- **Some damaged Pi and OMP add-on files are still not repaired.** Farhelm only replaces a file that is empty or a
  cut-off copy of its own. Any other content could be someone's edit, so it is refused as before, also in the rarer case
  that a power loss left it, for example a file of full length that ends in zeros. Pi and OMP then run without the
  add-on until someone deletes the file. That limit was the plan's choice.
- **The docs pages on wrappers and Codex** don't say that a wrapper can't ask for input during the check. Regular PRs
  don't edit docs pages, so I left a note for the next docs refresh. A second note covers the newly refused options.
- **One rule names another by an old path** (R-VWAAM names the place of R-KQHJK). The error is older than this work, and
  the queued plan `rules-reach-their-code` fixes it together with five others like it, so I left it to that plan.

No TODO entry carries any of these further.

## The PRs

- #6358: a conversation reported while the background service was down is recorded, also when the terminal is gone
- #6359: the leftovers of dead terminal tabs are removed together at the start
- #6360: programs run through `sudo` are no longer reported as stopped
- #6361: a damaged Pi or OMP add-on file is written again
- #6362: the error of a Codex wrapper that asks for input says so, such a launch no longer hangs, and a failed check
  leaves no background program
- #6363: systemd is asked to spare Farhelm's service when memory runs short
- #6364: Custom permission flags refuse three options that Farhelm passes itself
- #6365: an ended Grok Build 2.x session gives the true reason why Restart is unavailable
- #6366: the app's refusal of an old Grok choice names no command-line option
- #6367: Restart with… and Reset choices use the name of the field on screen

## Checks

Run now, on a rented Linux machine, through the test recorder:

- All unit tests of the protocol, the supervisor and the helm: 5304 of 5305 passed, 15 that only run on request were
  skipped (run `22c8b696-1094-4147-9d0e-adcc4ca3cc49`). The one that failed is new and had a fault of its own. I fixed
  it, and it passed with the other tests of its file (10 of 10, run `23f80ba5-d8ff-42eb-875a-507ee85e937f`).
- The desktop app's tests of the launcher, templates, session list, session pane and settings, on the code as delivered:
  2689 of 2689 passed (run `173f5923-8802-4941-9a71-52c79a7f0050`).
- End-to-end tests of stopping, deleting and restarting sessions, tabs, conversation reports, wrappers and directly
  integrated agents, with stand-ins for the agents: 322 of 322 passed (run `a1fde273-094e-4bc4-be94-a3d78b2d7c71`),
  except that one of them left out its part for zsh, which that machine doesn't have.
- End-to-end tests of the cleanup at the start, structured launches and agent listings: 49 of 49 passed (run
  `dfbbbeb4-5d20-4405-a4a8-cbaa103a1326`). One of them starts with many dead tabs and fails if the start takes as long
  as cleaning them up one by one.
- The end-to-end test with a real Podman, `podman_environments`: its one test that runs by default passed (run
  `f629a0d8-2f5c-4f8d-bbc0-ef9e85e7d322`).
- `cargo clippy --locked --all-targets -- -D warnings` on the protocol, the shared library, the helm, the supervisor,
  the command line and the desktop app, outside the recorder: no errors. After that only two tests changed. I ran it
  again on the helm and the app: no errors.

Between those runs and the delivered code only the two tests, docs notes and links changed.

Run now, outside the recorder, so without run ids: `cargo fmt --all`, the test sleep check, the changelog format check
and `python3 -B scripts/spec-for check`. No errors.

Earlier runs, all during this work:

- PR #6358 alone: 2 of 607 tests failed, both faults of new tests (run `a165f0ac-ecec-404f-9bee-c06a25f82f6d`).
- PRs #6358 to #6360: 209 supervisor tests (run `4cacf6de-47a5-4540-9137-34733d5fd2ba`) and 14 end-to-end tests (run
  `ca135c1a-56aa-4ca8-ac67-4604332c34bd`) passed.
- PRs #6358 to #6363: 540 supervisor tests (run `65198a77-f176-41bb-8ec4-a5a33bb2e60c`), 542 helm tests (run
  `7ec430c6-63cc-4cc1-8be8-6ac32b64e3b2`) and 39 end-to-end tests (run `7cd47ab0-ccb6-48a2-8078-be6e50163cfb`) passed.
- All ten, one step before the last round: two unit tests failed, the new one above and an old one that still expected
  the old refusal of Grok (run `d526accf-79b3-4071-8387-1b4dc9030cc3`). In the app, 1 of 2689 failed, a new test that
  expected "Grok" where the app says "Grok Build 2.x" (run `98bc04d5-dd42-4c83-9c31-463716d0bbc9`). The end-to-end tests
  passed, 49 of 49 (run `4e15c874-ecab-46aa-9f70-8858b1396957`). In the last round one more new app test failed, because
  it read a label from the wrong place (run `957bf507-9189-4125-bde6-bfe3d826f277`).

Not covered: `sudo` itself, a Mac, a Linux host with `hidepid`, a real power loss, systemd acting on memory pressure,
and real agents. Nobody looked at the running app.

Skipped: the app's reference pictures, because none shows a changed sentence; about 400 of the 772 end-to-end tests,
because I chose the ones for the code that changed; the unit tests of the command line and the shared library, because
nothing in them changed except one comment; the app's other tests, the installer's and the setup tests, because nothing
in them changed except one line of the service file, whose exact text a unit test checks; the end-to-end run of the real
app, because it touches none of the changed messages.

## Review gate

- **Code review** (Opus at high effort, fresh context): one reviewer per PR, and a second look at the Codex check
  (#6362) after I had bounded its wait. They read the code and ran nothing. They found three faults in the product.
  Delete refused before it had ended the terminal when a program under `sudo` kept starting others. A `sudo` program
  that ended at the last moment could be reported as still running. And the Codex error didn't say that a program may be
  left running. They also pointed out that Delete's wait was too short, that one old test would fail, and a number of
  tests, comments and changelog entries that promised too much. All of it is fixed. I left one optional idea: a dead tab
  found while a cleanup is running waits for the next round, about three seconds more, which is how the plan describes
  it. No code reviewer has read what came after: the fixes themselves, except the one on #6362, and the last wording
  changes. The spec reviewers read most of them, and the tests listed above ran on the code with all of them.
- **Spec-compliance review**: reviewed, corrected, then verified by a delta review. All reviewers were new to the work
  and used my own model (Opus). #6359 and #6367 changed no rule when they were finished and had no review of their own.
  For the other eight PRs, 14 reviewers shared the reading, and six more read what had changed afterwards. Four read the
  whole stack, and three read the changes since then. They found the endless wait of a Codex launch behind `sudo`, and
  two old tests that expected the old words. Everything else was a rule, comment, list or note that didn't match the
  code. All of it is fixed. Nobody has reviewed the last correction, to a docs note, again. Nothing needs your decision.
- **User-facing text review**: Gemini 4 Neon at high effort read the new words once and had four suggestions. I took
  two: a clumsy "itself" in the refusal of `--dangerously-bypass-hook-trust`, and the command line's refusal of old
  Grok, which now ends "Choose Grok Build 2.x instead. The option for it is --agent grok-build." I left two. A period
  instead of the semicolon before "Replace starts the session over": the same sentence for every other agent has the
  semicolon. And dropping "Restart stays unavailable until Farhelm can confirm Grok's saved conversation" for an ended
  session: the plan keeps that sentence. No one has reviewed the wording again.

### Landing

#### What else landed

Seven plans landed together in this round. `approval-cards-tell-everything` (#6280, #6291, #6300, #6306, #6319 and
#6321), `bulk-actions-cover-what-you-see` (#6308 to #6315, #6317 and #6318), `tab-closes-ask-and-report` (#6337 to
#6344) and `templates-apply-what-they-show` (#6292 to #6299) came before this one. `status-follows-the-agent` (#6372 to
#6375 and #6377 to #6383) and `checkout-spares-never-block` (#6326 to #6332) come after it.

None of the other six changes what this plan does. Both this plan and `templates-apply-what-they-show` changed the text
for templates that use the old Grok choice, and the two fit together.

Main had also gained work since this plan was built, and I read it against this plan. It doesn't conflict: the chat view
and its messages (#6246, #6248, #6252, #6269, #6271, #6275, #6278 and #6279), permission requests of Antigravity
(Farhelm) sessions (#6247, #6249 to #6251, #6270, #6272 and #6276), files sent, downloaded and dropped (#6281 to #6290),
containers (#6234 to #6243, and #6307), the template editor (#6302 to #6305) and a record of a flaky test (#6385). All
else was bookkeeping of plans.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug and nothing that needs a decision from you. They found one rule to
correct:

- The short form of the rule about the Codex check still promised that the check's programs are always ended. It now
  names the exception that the report describes, for a program that Farhelm may not end, such as `sudo` (#6362). The
  long form and the code already said so.

I also corrected an open review finding that described a part of this plan as still to come (#6367). It stays open. Two
other open findings only needed their lines wrapped again (#6361 and #6363). Four more reviewers then read the fixes of
the whole round, these included, and found no broken rule.

No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- The list of PRs says of #6362 that "a failed check leaves no background program". That leaves out the exception that
  the report itself gives under "A Codex launch behind such a wrapper could hang without end": a program of another user
  may still be running.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The most important is still that **nobody
tried this with a real `sudo`, on a Mac, or against a real memory shortage**.

From the landing's reviewers. I left both alone:

- **Delete can still refuse early on Linux for an agent that runs under `sudo`.** This is about sessions that do have a
  systemd scope, which this plan leaves out. If systemd can't end the scope, Delete refuses before it ends the terminal.
  A reviewer read that from the code, and nobody tried it. It was so before.
- **A wrong Goose session ID is still refused as a "Conversation ID"**, although the field on screen is called "Session
  ID". This plan corrected only the request for a missing ID and the help of Reset choices. It was so before, and I left
  it because new words on screen need a wording review of their own.

#### Checks

Checks run now, on the seven plans of this round together. What lands is the content of commit 1959c969. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. The lints and
unit tests ran with all of them, on commit b0ec903a. After that only these changed: the index of the review findings,
two of the findings, two changelog entries, a comment, and one test of the real app. So those results still count.

On the test worker (Linux on arm64):

- On b0ec903a: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On b0ec903a: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5744 passed, and the 19
  others are ignored by design (run f2445cf4-c4ba-42f2-b0cd-85e412b41bf2).
- On b0ec903a: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5925 passed, and the 15 others are ignored by design (run 30e51b9f-54b9-4581-81b9-0e629397392f).
- The first try of these, with the fixes still in progress, failed in the first lint because of two unused imports,
  which I removed. The unit tests passed in that try too: 5740 of the app (run ebef9e19-128a-400e-a8e6-d7cf59783ef6) and
  5924 others (run 95cb2898-04f1-4b5f-98c2-20f4a81383b7).
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit c2b9d779,
  which has the app's final code. The second, which starts, updates and ends the app, passed (run
  b74d5649-a020-4dfe-ae7a-5cbf6f349bb6). Of the first, 47 of 49 steps passed, the step that pastes is always skipped on
  Linux, and one failed (run d3d8df34-c9ff-407c-8378-7d40079af935). That is the step about the list's order, which the
  notes of `status-follows-the-agent` explain. With the step corrected, on 1959c969, 48 of 49 steps passed, all but the
  one that pastes (run 99f6d508-4cf5-4531-b14d-12db22cd01e2).

On a rented cloud machine (Linux on x86_64):

- On commit 699923bd, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run 931ae0c7-e110-44a6-a485-f9a6312eafea). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, which change the
  desktop app and how one kind of session dates its activity. The unit tests above cover both.
- On b0ec903a: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  679a3969-bbd0-4ef7-a6ae-66cbdd8386dc). So did the helm's 12 tests about forgetting a host (run
  759aa804-9393-40ac-8a25-c87a7f2858f1).
- With all the fixes: the five new tests of the landing and one older test beside them passed (run
  f1437e70-4d77-44aa-91c9-adab8b3c8f0b). Then I took out each fix by itself, and the test for it failed as it should:
  the age after lost output (run 35b55256-b2f5-4577-a2ed-49bd48e5570d), the banner about permissions (run
  274dff36-1604-46a1-99ce-bf43def3feae), the reason in a kept recording's notice (run
  ae5f1e99-b7d1-427b-b7c4-2f3e96b7ff98), and Send beside the recovery card (run 99b8a31e-6a75-4bd9-9b72-7f695bf85f4f).
  The fifth new test covers a case that already worked.
- While I fitted the plans to main, a compile check failed on a test that used a state main had dropped. I fixed the
  test.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on c2b9d779; nothing differs from the plans' own
  new pictures (run 41cfb169-3129-4adc-8970-adfce33f5440).
- These passed on 1959c969: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) names only `TRIAGE_OUTCOMES_ARCHIVE.md` among the changed files, which fails on
  main too.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real `sudo`, a real memory shortage and a real sleeping computer, for the plans about them. Tests imitate these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
