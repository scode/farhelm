### What this was about

Farhelm promises that sessions keep running when you close the app or lose the network. On a Linux host that depends on
a system setting called lingering. Without it, the system may stop everything the account runs once its last login ends,
and Farhelm's own SSH connection can be that last login. Host setup said only that Farhelm there "starts at login, not
at boot". The check of container hosts didn't look at the setting at all, so a host could show as ready and still lose
its containers when you closed Farhelm.

On 2026-12-24 you decided that host setup should say this and give the administrator's command. For container hosts you
chose to warn and offer a button that keeps sessions running after logout, with the check itself changing nothing. On
the planning page you approved showing the warning in New session and in Settings → Containers. This plan builds that.

### Things you should know

- **Host setup says it before and after.** The setup question for a Linux host now says that if the setting is refused,
  sessions may end when the account's last login closes. A run that could not turn it on repeats that and shows
  `sudo loginctl enable-linger` with the account's name. Setup still completes. Update asks no question, as before, and
  says the same in its finished run.
- **A refusal doesn't count when the setting is already on**, for example because an administrator ran the command.
  Setup, Update and the button then report success. The plan did not ask for that; without it, every later Update would
  repeat the warning.
- **The warning after a run is easy to miss.** With Details off, a host's row closes after a run that finished with a
  warning, and an Update never opens it. The message is there when you open the row. Hosts behaved this way before this
  plan, and the plan did not cover it.
- **Container hosts warn in New session and in Settings → Containers.** Both show the same text, the **Keep sessions
  running** button, a line saying that it applies to everything the account runs there, and the administrator's command.
  Launching works either way. Pressing the button in one place makes it busy in both, and a refusal shows in both.
- **The check never turns the setting on.** Host setup and Update do try to on the hosts they manage, as they did
  before. So on a machine that is both a container host and an ordinary Farhelm host, an automatic Update can also turn
  it on.
- **Only a clear "off" warns.** If the setting can't be read, Farhelm shows nothing and writes a line to its log.
- **A slow host.** After 20 seconds the app says that the host did not answer and that it may still turn the setting on.
  Farhelm waits up to a minute for the host. Unless the host clearly refused, it then checks the host again, so the
  warning goes away if the change was made. A refusal that comes after the 20 seconds is only in Farhelm's log.
- **An unusual account name is not put into the command.** The command starts with `sudo` and the name comes from the
  host, so anything but a plain name is shown as `<account>`.
- **Nobody watched sessions end at logout.** That comes from systemd's documentation and one of our test scripts, so
  every message says "may".

### Open questions and possible follow-ups

- **A second press of Enter in New session can launch.** If you press the button with Enter, it disappears a moment
  later when the warning clears, and keyboard focus moves to the closest control. There, a fresh press of Enter launches
  the session, as it does on most controls of that dialog, perhaps before you finished setting it up. Holding Enter down
  does nothing there, since a change that landed in the meantime made a held key stop when focus moves. The plan asked
  for the closest control, so this was left as it is. When a sandbox snapshot build finishes, focus goes to a button
  that opens Settings instead, for this reason. Doing something similar here needs either a new control in the dialog or
  focus on Cancel, where a stray Enter would throw away the draft. That is a product choice, so it is left to you.
- **User docs.** The page on adding a remote host still says only that Farhelm starts at login when the setting is
  refused, not that sessions may end. Pages that say sessions keep running don't mention the exception, and the
  container pages don't mention lingering. Code changes may not edit those pages, so a note for the next docs refresh
  covers all of it.

### The PRs

- #6138: host setup says when sessions may end at logout, with the administrator's command.
- #6155: container hosts warn about it in New session and Settings → Containers, with the button.

### Checks

The stack was rebased onto a newer main before the wording changes. The only conflicts were in the lists of review
findings and decisions.

Run now, on this Linux machine, on the rebased stack with the final wording:

- `cargo nextest run -p farhelm-helm -p farhelm-gui --lib`, limited to lingering, containers, host setup, the launcher's
  environments and recipes, the shared button and keyboard focus: 446 passed, 0 failed; run
  `4bad4489-c945-4b3c-bd0b-a4967a97e107`.
- A full update of the app's reference screenshots: only the setup question and the two warning pictures changed, dark
  and light. All six were looked at and published; run `c1f89b63-b96d-42b2-bea7-63319870e7ad`.
- The spec tree check, the changelog format check, the test sleep check and formatting: clean.
- Clippy for the helm, the app and the messages between them, tests included: clean.

Reused from before the rebase. Since then the plan's own code changed only in the wording and in one comment. Two helm
changes landed on main meanwhile: hiding unusual proxy passwords in container errors, whose tests are in the run above,
and refusing a flag in Claude's custom permission settings, which has nothing to do with this work.

- The whole helm suite (`cargo nextest run -p farhelm-helm`): 2382 passed, 2 skipped; run
  `73190f6d-d600-476b-a47b-8629d3922fd1`.
- With the original 20-second limit put back on purpose, the test for a late success fails, as it should; run
  `060bc43d-8ba4-44fa-8439-c1452344825c`.

Skipped, with the reason:

- Turning lingering on for a real account, and watching sessions end at logout: the tests script the host's answers. A
  real test would change this machine's login settings, and the plan asked for no experiment.
- End-to-end, installer and provisioning runs: no installer, supervisor or message format between hosts changed. The
  shell text that host setup runs to turn lingering on did change; its test runs it in a real shell with a stand-in for
  `loginctl`.
- The Mac: nothing in the change is specific to it, and no Mac was used.

### Reviews

- **Code review** (Opus, high effort), once per PR. The first PR had three findings: two were fixed, and the third is
  the closed row described above. The second PR had eight, all addressed. The most important: Farhelm gave up on the
  host at the same moment it told you that the change might still go through, so a late success would almost never have
  cleared the warning.
- **Spec-compliance review**: both PRs were reviewed, then corrected locally, in wording and references only. The review
  of the whole stack was clean. After it came two comment citations, a PR link, the rebase and the wording fixes, which
  were checked locally: they change no rule and bring no new rules into play. Two approved summary lines differ from the
  plan's text. The one on container hosts (R-8A4M7) said that Farhelm turns the setting on only when the user chooses;
  it now says that host setup and Update may do so too, as they already did. The one on the setup question (R-QS055) now
  also says that a run that could not turn the setting on repeats the warning and gives the administrator's command,
  which the plan had only in the rule's detail.
- **User-facing text review**: five wording fixes, all taken word for word. This machine is signed out of Antigravity,
  so the plan was blocked on this review, and the landing monitor ran it on its own machine (Gemini 4 Neon, high effort,
  over both PRs). The fixes split the long sentences in the setup question and the finished run, say "on this host"
  instead of "here", and make clear that a slow host may still turn the setting on. The review also settled that the
  setup question needs no administrator's command, since nothing has been refused yet at that point. It was not run
  again, because no other wording changed.

### Landing

#### What else landed

This plan landed right after `drop-settled-findings` (#6162), which only takes settled findings out of the review queue,
and right before `removed-credentials-stay-removed` (#6136, #6137, #6149, #6158, #6159), which closes five gaps that
could leave a token on a host after you removed it.

Main had also gained the approval card and question warning plans (#6150 to #6153, #6144, #6145, #6146 and #6148) and
one note about a decision (#6167) since this plan was last rebased. The reviewers read all of this together and found
one link. `drop-settled-findings` drops a finding about a login service that has stopped answering, because Farhelm
already handled the usual case. This plan would have made that untrue. The first fix below restores it. They found no
other place where one change upsets another. The rebase met conflicts only in the lists of findings and decisions, where
I kept both sides.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. No rule is broken and nothing needs a decision before landing. I fixed the two things they
asked for, and a third that turned up later:

- **Setup or Update could fail on a host whose login service has stopped answering.** The plan's step that turns the
  setting on may ask that service twice, and each question can take about 25 seconds to give up. The step had 30 seconds
  in all. When they ran out, the whole setup or Update failed, where before the plan such a host only got the warning.
  After a failed Update, the host would have the new files but still run the old version. The step now has 60 seconds,
  enough for both questions, so on such a host it should end with the warning (#6138). A host that is stuck in some
  other way for longer than that still fails the run, as before the plan. All of this comes from reading the code and
  from how long such a question usually takes to give up. Nobody reproduced it, and no test covers it.
- **The Containers settings were missing from the list that says which parts of the app follow which rule.** The rule is
  the one on what a host's setup may change (R-07RYQ). Nothing changes in the app (#6155).
- **A finding that this plan happens to fix was still in the review queue.** It asked for one missing entry in the
  description of the Containers settings, which this plan adds (`trailing-gui-split-children-omit-store-depends.md`). It
  has left the queue, and your decision on it is in the archive, marked as done (#6155).

Another reviewer then checked the first two fixes by reading, found them correct, and found the third. I checked that
one myself, since it only changes the lists of findings and decisions.

#### What changed in the report

- The report's test results are from before the last rebase and the landing's fixes. The results below replace them.
- The report says that keeping a second Enter from launching needs a new control or focus on Cancel. A reviewer found a
  third way: see the first leftover.

#### Leftovers

- **A second press of Enter in New session can launch.** This is the executor's leftover, and it still stands. You press
  **Keep sessions running** with Enter, nothing seems to happen until Farhelm has checked the host again, and you press
  Enter once more just as the button goes away. The session then starts. One reviewer called this a real bug that
  deserves a fix, and another asked for none, because the report leaves the choice to you. The first suggested moving
  keyboard focus to **More options**: it is always there when you start an agent, and Enter on it only opens or closes
  the options. When you start a command instead of an agent, that button isn't there, so another place would be needed.
  I left it alone, because the plan asked for the closest control and changing that is your choice. If you want it
  changed, ask for a follow-up that covers the next point too.
- **The same can happen in Settings → Containers, with another host.** A reviewer found this; it isn't in the report. If
  two hosts in a row show the warning, and you press Enter or Space again just as the first one's button goes away, the
  second press turns the setting on for your account on the next host. Focus on **Refresh** would avoid it. I left it,
  because here too the plan asked for the closest control. No session or file is lost, but Farhelm has no button that
  turns the setting off again; that has to be done on the host.
- **After a setup or Update that couldn't turn the setting on, the opened host row shows the same long message twice.**
  The plan asked for it in both places, so I left it.

The executor's other points stand as well:

- With Details off, the warning after a run is easy to miss. Hosts behaved this way before, and the plan didn't cover
  it.
- A refusal that comes after 20 seconds is only in Farhelm's log. The plan chose that; the warning and the
  administrator's command stay on screen.
- The user docs don't mention any of this yet. Code changes may not edit those pages, so a note for the next docs
  refresh covers it.
- Nobody has watched sessions end at logout. That would mean changing a machine's login settings, and the plan asked for
  no experiment.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit ada01d46. Merging gives
the commits new ids on main, which has meanwhile gained planning documents and a change to seven entries in the list of
review decisions (#6174). The tests ran on two earlier commits. Commit bea98222 has all three plans without the
landing's fixes. Commit 07aa4ed1 adds them, except for the last finding that left the review queue, so it differs from
ada01d46 only in the lists of findings and decisions.

On the test worker (Linux on arm64):

- All unit tests of the helm, `cargo nextest run --locked -p farhelm-helm --lib`, on commit 07aa4ed1; 2393 passed, and
  the 2 others are ignored by design (run df01325a-87b3-4c7b-8e27-eb9fe9ec5041). Three of the 2393 (two host setups and
  the end of a running session's process during an uninstall) skipped themselves, because the program they need wasn't
  where they look for it.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`, on commit 07aa4ed1, and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`, on commit bea98222; both passed.
- These ran on commit bea98222. They still count, because the landing's only change to the code is how long one step of
  a host's setup may take:
  - the unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
    5336 passed, with the same three skipping themselves, and the 15 others are ignored by design (run
    6736a24b-8f89-4c03-9b2b-16191e5bb50a);
  - the unit tests of the desktop app and of the terminal's data model,
    `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5381 passed, and the 19 others are ignored
    by design (run dc4077a0-d5e9-4186-9755-3cc2e9ba1540);
  - 192 end-to-end tests of listings, agents' requests, new sessions, uploads, chat sessions, starting and stopping,
    duplicate hosts and old container sessions,
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(agent_listing_real_stack|agent_relay|host_creates|direct_agents|direct_viewer|session_lifecycle|structured_launches|merged_hosts|containerized_sessions)::/)'`;
    all passed. One of them skipped the part that needs zsh (run 9160c6be-f941-46c6-a0a4-f7b534ee9ffd);
  - the test with a real container, `cargo nextest run -p farhelm --test e2e -E 'test(/^podman_environments::/)'`;
    passed (run 57a03b19-bc38-41c4-9d6c-814a6f9f6646). It sets one up, delivers an API credential, uses it, pauses and
    resumes it, and deletes it;
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    e53ae7c4-2e1a-450a-9e58-13733ab24b55).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit bea98222; all matched (run
  1cf222d1-6e53-40bb-bbc6-6eaeb9e44fd6). They still count, because the landing's fixes change nothing on screen.
- `python3 -B scripts/test-gui-agent.py`, which tests a development tool that no plan here changes, passed on commit
  07aa4ed1 and then failed once on commit ada01d46, when the machine was very busy. I didn't keep that run's output, so
  I can't say which of its tests failed. It then passed six times in a row on the same commit (the last run is
  bdaffdcf-f05b-4c4e-b9f1-35d0e16617ad).
- These passed on commit ada01d46: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the plans' documents, except the archive of triage decisions, which
  fails on main too.

Skipped:

- A real setup of an ordinary host, although `warn-sessions-end-at-logout` changes one step of it. The two tests that do
  one skipped themselves on the test worker, because the built program wasn't where they look for it. They would not
  have tried the changed step, which they replace with a stand-in. Unit tests cover that step with a stand-in for the
  system's own tool.
- Turning the setting on that keeps sessions running after logout, on a real account, and watching sessions end without
  it. That would change a machine's login settings.
- A real Tensorlake sandbox, because it costs money.
- A take-over of a real SSH host. No test does that, and unit tests with a stand-in for the connection cover the changed
  steps.
- The real app, driven from outside. The new warning is covered by unit tests and reference pictures.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.
