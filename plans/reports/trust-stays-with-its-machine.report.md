## What this was about

A choice you make for one machine or one session should not carry over to something you didn't choose. The review queue
held four rare ways it could, and on 2026-12-24 you decided to close them all, each with its smallest fix:

- **Replace as guarded instead.** This answer copies the old session's settings, as its host listed them. Farhelm also
  saved them as your own last choice. So a wrapper command written by a remote host or an agent could become your
  default on every host. You decided to remember nothing from a copied session.
- **Container templates.** A launch template names its container host by the host's entry. After you accepted a new
  machine there, the template started containers on it without asking and gave it the recipe's credentials. You decided
  to disable such templates when a new machine is accepted.
- **Tailscale short names.** Farhelm also matched the hostname a machine reports for itself, and any machine can report
  any name. Another machine could make your host's name ambiguous, so that Farhelm refused to connect. If yours was
  gone, Farhelm could connect to the other one, trust it, and send it a password you typed. You decided to use
  Tailscale's own unique name.
- **Automatic folder trust.** With this on, an agent trusts every folder it starts in without asking, so a repository's
  own hooks and commands can run. Turning it off for an agent could be undone by a power loss shortly afterwards. You
  decided to save it the way other withdrawn permissions are saved.

All four problems were still there, and all four are fixed as you decided, with the limits listed further down:

- After Replace as guarded instead, the New session dialog offers the same remembered wrapper, permission mode and
  recent setups as before. Replace with…, where you review the settings yourself, still remembers them.
- After you accept a new machine for a container host, its templates say that their container host is unavailable until
  you pick one again. Its recent container setups are gone, and it is no longer remembered as the last container host.
- A short Tailscale name finds only the machine Tailscale gave that name. On a network where Tailscale gives no machine
  a name, as some self-hosted control servers do, the reported names work as before.
- Folder trust that shows as off stays off after a power loss. On a Mac the drive's own cache can still lose the last
  moments, a limit you accepted earlier for all such settings.

## Things you should know

- **Some Tailscale hosts stop connecting after the update.** This affects a host you added under a short name that its
  machine only reports for itself, for example because the machine was renamed in Tailscale, or because Tailscale added
  "-1" to a name that was taken. You accepted that such a host needs its address changed to the name Tailscale shows.
  The changelog note says so.
- **If such a host still holds containers or recipe images, its address can't be changed.** Farhelm refuses the change
  until they are cleaned up, and they can't be cleaned up while the host can't be reached. Its sessions keep running and
  nothing is deleted, but you can't get to them. Renaming a container host in Tailscale later has the same effect. If
  another machine has the saved name, Farhelm tries that machine instead. This plan stopped on that question, and the
  landing monitor answered it for you on 2026-12-25: keep the refusal, and have it name the way out. For a host saved as
  `dev`, the refusal now ends with: "If Farhelm can't reach this host because it has a different name in Tailscale,
  renaming it there to "dev" makes it reachable again once no other machine uses that name." That takes permission to
  rename machines there. Without it the host stays stuck, which the answer accepted. The rule that protects container
  hosts records the gap (`R-S6JK2`).
- **That sentence shows only when an address change is refused**, not when Farhelm refuses to remove the host or to
  change its Tailscale setting. It also shows on a network where Tailscale gives no machine a name. Renaming the machine
  may not help there, but Farhelm can't recognize such a network at that point.
- **The refusals that protect a container host are worded differently.** Farhelm shows one of two when you try to change
  such a host's address, remove it or change its Tailscale setting. The wording review suggested both changes. "this
  host runs environments that must be deleted first" became "This host still has a container to delete first" (or
  "containers"). The one about recipe images now ends with "Clean them up on this host first." When they show is
  unchanged.
- **A later plan will ease this.** On 2026-12-24 you decided that a container host's address may change once Farhelm has
  confirmed that the new address reaches the same machine and account. The `containers-leave-nothing-behind` plan builds
  that.
- **Templates are disabled only at the moment you accept a new machine.** Two cases are therefore not covered, and a
  template there still starts containers on the machine the host's entry now reaches, with the recipe's credentials and
  without asking. One is a container host without Farhelm installed: it never asks you to accept a new machine. The
  other is a new machine you accepted before this update. Check those templates yourself. The plan left both out of
  scope.
- **Reinstalling Farhelm on the same container host disables its templates too.** Farhelm can't tell a reinstall from a
  different machine, and you accept both the same way. Pick the container host again in each template.
- **Replace as guarded instead still remembers one thing: the folder.** The session's folder joins the folders Farhelm
  suggests for that host, as with a plain Replace. Your decision said "Remember nothing from a copied session". I read
  it as covering the wrapper, the permission mode and recent setups, because the plan's detailed rule text names only
  those, and I worded the rule to match. If you meant the folder too, that is a small follow-up, and plain Replace
  should then change with it.
- **A wrapper saved by an earlier version stays** until you launch that agent with another wrapper or none. If you have
  used Replace as guarded instead on a session from a remote host, check the wrapper that the New session dialog offers
  for that agent. The plan left settings that were already saved out of scope.
- **One extra test.** The test that checks how withdrawn permissions are saved now also covers consent to agent hook
  setup, which the rule named but the test had missed. That code was already right. The PRs also hold a few small text
  cleanups in the rules, none of which changes what a rule asks for.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **The `containers-leave-nothing-behind` plan needs a small update before it runs.** It was written before this plan
  changed the refusals. It should also replace the new sentence about renaming, its tests and the recorded gap, and drop
  its step that shortens the refusal about recipe images, which is already done in other words. I couldn't do this
  because an executor may not edit plans. I recommend adding it to that plan; otherwise its executor has to notice it.
- **The app doesn't say that accepting a new machine disables its container templates.** The help of the action that
  accepts it and the notice on the host name only the permissions, credentials and tunnels that are reset. The Manage
  hosts docs page leaves it out too. I left the app's text because the plan called for no new wording, and the docs page
  because code changes don't edit docs pages. I recommend adding a few words to the app's two texts in a small
  follow-up, since you otherwise first learn of it when a template refuses to start. The next docs refresh can pick up
  the page from the changelog note.
- **A template that was open while you accepted the new machine can still end up pointing at it.** If a container
  template is open in the editor when you accept a new machine for its host, saving it afterwards restores the host
  choice. The template then starts containers on the new machine without asking, with the recipe's credentials. Undoing
  a template's delete does the same if you accepted the machine in the roughly ten seconds that Undo is offered. I left
  this because the plan put open dialogs out of scope, and closing it needs a mechanism of its own for an unusual order
  of steps. I recommend leaving it.
- **A machine shared from another tailnet can still take or block a short name.** Tailscale gives it a name of its own,
  which can start with the same word as yours. While both are in your tailnet, Farhelm refuses the short name and asks
  for another name or IP. If yours has left the tailnet, the short name finds the shared machine, and Farhelm connects
  to it and could send it a password you type. Adding the host by its full Tailscale name or IP avoids both. This was so
  before. I left it because your decision covers only names that machines report for themselves.
- **One written rule is less exact than the code.** It says that any change to the host list may be lost in a power
  loss. Changes that withdraw a permission, and removing a host, are in fact saved so that they survive one, as another
  rule says (`R-10W5P`, `R-7D4YH`). The behavior is right. I left the text because it was so before this plan and is
  outside the rules it was asked to change.

## The PRs

- #6147: Replace as guarded instead no longer changes your defaults.
- #6156: container templates are disabled, and recent setups forgotten, when a host becomes a new machine.
- #6157: short Tailscale names match only assigned names.
- #6160: turning off folder trust survives a power loss.

## Checks

Run, all on Linux, the tests through the test recorder:

- The Replace, remembered-settings and launcher request tests of the helm and the app, on #6147: 330 passed (run
  `1e653846-01a9-413f-807a-e1b2798b4193`).
- The adoption, template, container setup, configuration import and live-update tests on #6156: 251 passed (run
  `6ed8c654-a5fc-4dce-b5e3-de772152d376`). An earlier run had one failure in a new test, whose setup didn't register the
  host it added (run `8a7bc3b7-816c-49cf-9442-5687be51ca37`). I fixed the test; the product code was not involved.
- The Tailscale, trust, checkout settings and adoption tests at the top of the stack: 147 passed (run
  `2ad6c29c-62d5-4310-9209-4f304fde733e`), and after the last test change 129 passed (run
  `15442e9f-257a-4d72-b38a-0ca7eb5f5df0`).
- After the question about unreachable container hosts was answered, the stack moved onto a newer main, which left each
  PR's own change as it was. The container host, Tailscale, adoption, Replace, trust and launcher request tests then ran
  again at the top of the stack: 293 passed (run `df60b425-eda6-4776-b175-738f96ff0807`).
- After the wording review the stack moved onto a newer main once more, again without changing a PR's own change. With
  the new wording in, the same areas ran again at the top of the stack. The helm and the shared types: 461 passed (run
  `f83fe164-5cbb-477d-b01c-8409d525980c`), with
  `cargo nextest run --locked -p farhelm-helm -p farhelm-proto -E 'test(/podman/) | test(/tailscale/) | test(/adopt/) | test(/template/) | test(/replace/) | test(/trust/) | test(/config_bundle/) | test(/retarget/) | test(/remember/) | test(/session_requests/)'`.
  The app: 575 passed (run `55b3d139-a168-4f13-a2b6-050309e4b5d0`), with
  `cargo nextest run --locked -p farhelm-gui -E 'test(/replace/) | test(/request_tests/) | test(/guarded/) | test(/hosts::/)'`.
- Clippy with warnings denied for the helm, the app and the shared types; the spec, changelog format and test delay
  checks, all on the final code.

After the first two runs, only comments, rule texts and changelog notes changed in those two PRs.

Skipped:

- The end-to-end, installer and desktop rendering suites. No screen layout, message to a host, database layout or
  installer step changed. The only visible text that changed is the refusals described above, and the tests that ran
  check their exact words.
- A real power loss, and a real Tailscale network. The tests check the write setting that protects against the first,
  and use made-up status data in Tailscale's format for the second.

## Review gate

- One independent code review per PR (Opus, high effort). #6147 had three small findings and #6156 three, all in tests
  or comments; the most useful was a new test that could not have caught the mistake it described. #6157 had none, and
  its addition after the question was answered had four small ones in tests, comments and the changelog note. #6160 had
  one wording fix in a test. All are fixed.
- Spec-compliance review per PR. #6147 and #6156 were reviewed, then verified through a second review of the changes.
  #6157 was reviewed, then corrected locally (its changelog note). #6160 was reviewed clean.
- Spec-compliance review of the whole stack: two text fixes, and the finding that became the question about container
  hosts. The change after the answer had a second review of its own, and was reviewed clean. The wording changes after
  that were checked by the executor alone: they change no rule, and no new rule applies to them.
- Review of in-app wording: required to run on Gemini 4 Neon, which was signed out where this plan ran then, so the
  landing monitor ran it over the whole stack and sent back three findings. All three were taken word for word: the new
  sentence and the two older refusals it follows.

### Landing

#### What else landed

This plan landed second in its round, after `menus-act-on-what-you-chose` (#6175 to #6179) and before
`restored-backup-keeps-newer-work` (#6181 to #6183). The first one meets this plan in one place: it keeps an unfinished
launch form until you come back to it. A container form that you filled in before accepting a new machine can therefore
wait longer than before, and it still names that host. The plan had already left open forms out of scope. The other plan
has nothing to do with this one's work.

Main had gained more since this plan was built, and none of it upsets the plan: removed credentials that stay removed
(#6136, #6137, #6149, #6158 and #6159), a warning when a Linux host may end your sessions at logout (#6138 and #6155),
chat answers and `/clear` (#6168 to #6173), failed restarts (#6140, #6154 and #6163), and deletes that spare what you
use (#6164 to #6166). The credential work also changed what happens when you accept a new machine. Both sets of steps
now run together there, and either all of them are saved or none. The rest were records of plans and review findings
(#6162, #6186 and #6189). The rebase changed none of this plan's code or rules.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found nothing to fix, no bug that this plan brings in, and nothing that needs a
decision from you. The landing changed nothing in this plan.

The entry in `TODO.md` about your decision on renamed Tailscale hosts (#6167) still matches what lands.

#### What changed in the report

- The report says that the `containers-leave-nothing-behind` plan needs a small update before it runs. An executor has
  since started on it, and its text still quotes the refusal as it was. That executor, or the landing of its work, has
  to take over the new wording, the sentence about renaming with its tests, and the gap recorded in the rule. I left the
  plan's text alone, because nobody may edit a plan that an executor is working on. I have noted the point in the
  landing monitor's own log, so that the landing checks it.
- The report's test results are from before the rebase. The results below are from after it.

#### Leftovers

The executor's other four follow-ups still stand, with the reasons given in the report: the app doesn't say that
accepting a new machine disables its container templates, a template that was open or whose delete you undo can point at
the new machine again, a machine shared from another tailnet can take or block a short name, and one written rule is
less exact than the code. So does the point about the suggested folder that Replace as guarded instead still remembers.

From the landing's reviewers. I left all four alone:

- **A container launch that is running while you accept a new machine can put that host back among your recent setups,
  and make it the last container host again.** The old connection would have to finish the launch around the moment you
  accept. A reviewer found it by reading, and nobody reproduced it. It was possible before. I left it because it takes a
  coincidence of moments, and no template starts anything because of it.
- **The list of templates doesn't say plainly that a template is disabled.** It says "on host 0", and using the template
  says that it names a place that is unavailable here. Only the editor says "Unavailable host". The report and the
  release note's draft say that the templates tell you their container host is unavailable, which is a little more than
  the list does. An import of settings has shown the same until now. I left it because the plan asked for the existing
  words.
- **If you import settings that list this very machine as a container host, its container templates can start on the
  first installation that answers there.** Farhelm doesn't ask first, because the imported entry has no identity yet.
  That was so before, and the plan doesn't cover imports, so I left it.
- **When a whole tailnet gets a new domain name, the new hint suggests renaming the machine to the name it already
  has.** This is new with the plan, because the refusal had no hint before. I left it because the sentence starts with
  "If" and claims nothing false, and such a change is rare.

The Manage hosts page of the docs still leaves out the disabled templates, for the reason given in the report.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 065a22ad. Merging gives
the commits new ids on main, which has meanwhile gained only planning documents, review findings and triage decisions.

The tests ran on several commits, because the landing kept fixing `restored-backup-keeps-newer-work` in between. Commit
44452dde has all three plans, with only what the rebase needed. The later ones add the landing's fixes: the menu tests
of `menus-act-on-what-you-chose`, and what Restart does with a newer chat in `restored-backup-keeps-newer-work`. The
last tests ran on the final code; after them only a comment, a sentence of a written rule and a history entry changed.

On the test worker (Linux on arm64), on the final code:

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`; both passed.
- The supervisor's unit tests, `cargo nextest run --locked -p farhelm-supervisor --lib`; all 2356 passed, and the 12
  others are ignored by design (run ff8a0762-da32-4e35-8b41-c34b97409d95).
- The two new Restart tests alone; both passed (run d6c9203d-4f68-47b9-9b4d-41cb4eeafc73). I then broke the fix in four
  ways on purpose, one at a time, and each time at least one of the two tests failed, as it should (runs
  5ce80098-f591-4982-92e6-e973fa6f6357, 5e5a7f18-3470-421e-af55-0210b0d373d2, fdad4f11-f2b1-4e44-9053-c5b1220a6d17 and
  8c0d4daa-b22c-4ed2-a603-9d446f01e8f3).

On the test worker, on earlier commits. These still count, because the later fixes don't touch what they cover, or were
tested again as listed here:

- On 44452dde, all passed:
  - the unit tests of the desktop app and of the terminal's data model,
    `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5418 passed, and the 19 others are ignored
    by design (run 2413385b-0b38-494d-9900-a6b7acca96db);
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    4de4ca7f-92a5-48d1-bad0-17fa1d07ef9a);
  - the unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
    5390 passed, and the 15 others are ignored by design (run 398d4611-e195-43ff-a374-668ec4bcf1cc);
  - 405 end-to-end tests of attachments, new sessions, restarts, chat sessions, starting and stopping, terminals that
    outlive the supervisor, and duplicate hosts (run 2d2f4c2a-b3eb-4451-b955-72526be808e9). One of them skipped the part
    that needs zsh.
- With the first version of the Restart fix, the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`: 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 16753b45-7a78-44ba-90b3-c249babc8c6e); the second, which starts, updates and ends the
  app, passed (run d47f3498-97d5-45de-ae81-d65b32304435).
- After the menu tests had moved to the real fonts, the desktop app's unit tests again; all 5381 passed, and the 19
  others are ignored by design (run ef7a2e81-654b-4a61-8aca-d4e18ae4d4f5).

On a rented cloud machine (Linux on x86_64), twice, with an early and a nearly final version of the Restart fix: 254
end-to-end tests of attachments, new sessions, restarts, chat sessions, starting and stopping, and duplicate hosts. The
first time all passed (run 882493e6-7abd-46e6-b966-bb69e2c6c43a). The second time 253 passed and one failed (run
2fa0cc18-2200-4a7d-be6c-ca48e93691df). Each time, the part of one test that needs zsh skipped itself.

Runs that failed:

- **One end-to-end test about jobs that a session starts in its own tmux server**, in that second run on the cloud
  machine. It failed while it set itself up, before it reached anything that these plans change: tmux had not moved its
  job to the place where the test expects it. The test passed in both earlier runs, and then 30 times in a row on its
  own on the same machine. I don't know why it failed. Load on that machine is my guess, because the test ran there
  beside others, but nothing I kept shows it. After a single failure I did not list it as an unreliable test.
- **My own first version of a new Restart test**, twice, because it counted a message wrongly (run
  1ce1f43d-7cb0-4bd8-a0b2-ca6e02c1b7d4 on the worker, and run f888ed40-b94d-4c24-a169-ff2bba39afa8 on the cloud machine;
  every other test in them passed).
- **An unfinished version of that test**, which did not compile, so nothing was tested (runs
  f0d4567e-d218-4b8b-a394-93f839b83f0f and a50eca1d-c84c-494d-8573-a26b38852a66, and four with deliberate faults:
  79948135-56c3-4979-8e7a-f6b075c22e76, 48ca3e9e-956e-4bde-921d-2b4404be0134, 8daa511e-44ed-4f46-acf0-2ca0bd2cfe76 and
  43f3b8e3-d5c3-49f5-9a1c-200b04e4ea59).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on 44452dde; nothing differs (run
  22eca7ba-af75-4afa-9628-dd5e1780ca68).
- These passed on commit 065a22ad, except the check of the desktop app's own lint rules (`check-gui-lints.py`), which
  ran before the last fixes to the supervisor: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/test-gui-agent.py` and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the Markdown files that the plans change, except the archive of triage
  decisions, which fails on main too.

Skipped:

- A real Antigravity account, because it costs money and a real agent can't be made to fail at a chosen moment. The
  tests use a stand-in.
- A real backup of a real installation, and a real power loss. The tests build the same state themselves.
- A real Tailscale network with a renamed machine. The tests use recorded answers.
- The three tests that install or uninstall a real Farhelm. They skipped themselves and count as passed, because the
  built program wasn't where they look for it. The plans don't change installing or uninstalling.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.
