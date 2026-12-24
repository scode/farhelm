## What this was about

Three things in the session launcher got in the way of using Tensorlake sandboxes:

- **New sandbox** was missing from the Host menu until you had saved a Tensorlake API key, so someone who had never
  opened Settings → Tensorlake couldn't learn that a session can run in a sandbox.
- Once Farhelm's SSH key existed, choosing New sandbox showed the long `tl sbx ssh keys add` command on every launch,
  even years after you had run it. It pushed the agent choices down.
- **Save as template** wasn't offered for a new sandbox, so you had to build the same template again by hand in the
  Templates dialog.

You picked this entry from `TODO.md` for planning. At planning you chose to have the launcher remind you to register the
SSH key only until some recipe has a built snapshot, and you approved the wording of that rule.

The launcher now does this:

- The Host menu always lists New sandbox once the hosts have loaded. The row says **needs setup** while the API key or
  Farhelm's SSH key is missing.
- With New sandbox chosen, one line says what to do next: why the Tensorlake settings couldn't be read, which key is
  missing, or a reminder to register the SSH key. A button beside it, **Open Settings → Tensorlake**, opens that page
  and keeps what you had entered. When you close Settings, the launcher checks the keys again. Once both keys are there
  and some recipe has a built snapshot, the line and its button go away.
- The registration command is gone from the launcher. It is in Settings → Tensorlake, as before.
- Save as template is offered for a new sandbox and a new container. The template keeps the recipe and where it runs, so
  each launch from it makes a new sandbox or container.

## Things you should know

- **The reminder has limits.** Farhelm can't ask Tensorlake whether the key is registered. Building a snapshot uses the
  key, so a built snapshot shows that it was registered then. If you replace the key or switch to another Tensorlake
  account after that, no reminder shows. The launch or build that Tensorlake then refuses says how to register the key.
- **Pressing Enter after a build.** The registration command had a Copy button, and removing it had a side effect. When
  a snapshot build finished, its own button disappeared, and keyboard focus moved to Copy if it had been there. Without
  Copy, focus would have moved to Launch. Pressing Enter again would then have opened the question that comes before
  creating a billed sandbox, or created the sandbox at once if you had turned that question off. I fixed this before
  delivery. Focus now moves to the launcher's **Open Settings → Recipes** button, which stays after the last build has
  finished. It also goes there if the build finishes while you are in Settings and you then close Settings.
- **Three spec edits the plan did not list.** They all describe that change. The sandbox rules now say where focus goes
  after a finished build (R-X40DV). The keyboard focus rule you confirmed on 2026-11-10 said that when the focused
  control disappears, focus goes to the closest one left, or to one named by the action that removed it. It now says
  "the action or pushed update that removed it", because a finished build is not an action of yours (R-KR9GC, and the
  same in the focus code's own rules, R-RW94D). Focus still never leaves the dialog. I made these edits without stopping
  to ask because the spec already said that a finished build never launches anything by itself, and they extend that to
  the next press of Enter. Say so if you want the confirmed focus rule left as it was.
- **After setup, focus can move to a control where Enter costs money.** This needs the Open Settings → Tensorlake button
  to have keyboard focus when you come back from Settings, and the setup line to go away then, because both keys are
  there and some recipe has a snapshot. Focus then moves to the closest control, as the plan asked.
  - If another recipe has no snapshot, that is Build snapshot. An Enter pressed at that moment starts a build without
    asking.
  - If every recipe has a snapshot, it is a control such as Recipe or the Agent and Command tabs, where Enter launches.
    If the rest of the form is complete, that opens the question that comes before creating a billed sandbox, or creates
    the sandbox at once if you turned that question off. I read this in the code and did not test it.

  Someone setting up for the first time usually doesn't meet either, because until a first snapshot is built the line
  stays as the reminder. See the follow-ups.
- **Containers got Save as template too.** Your entry asked for it for sandboxes. One condition held it back for both,
  and the plan included containers.
- **What a saved template keeps by default.** The Host row in the save checklist decides whether the template keeps the
  recipe and where it runs. It starts checked when you picked the sandbox or container yourself, or took it from a
  recent setup or a template. It starts unchecked when Clone, or New opened beside a sandbox or container session,
  filled it in.
- **The same words can show twice.** While a key is missing, the setup line and each recipe without a snapshot say so in
  the same words. The plan chose this over a second wording for the same fact.

## Open questions and possible follow-ups

- **Where should focus go after setup?** I recommend a place where Enter can't cost money. Open Settings → Recipes, used
  after a finished build, would do, but the launcher hides that button when no recipe needs a build, so it would have to
  be shown in that case too. It would still be a small change. The alternative is to leave focus on the closest control.
  I left it because the plan you approved says focus goes to the closest control. It is not recorded anywhere else.
- **One sentence on the docs website is out of date.** The start-a-session page says the menu offers New sandbox "When
  you have sandbox or container recipes set up". Code changes don't edit those pages, so I left a note for the next docs
  refresh in `website/docs-notes.d/`.
- **Next step for the disposable environments and Tensorlake effort.** The next step in the effort is the Settings tabs,
  the Tensorlake setup wizard, and taking Tensorlake out of Experimental.
  - What this plan showed: the launcher needs only one way into the setup, and it now has it. A wizard could open from
    the same button. The checks behind the line (settings read, API key, SSH key, first snapshot) are also the steps a
    wizard would walk through. The step Farhelm can't check, registering the key, stays a manual one whatever the wizard
    looks like.
  - What is still open: whether you want tabs, a wizard or both, and what counts as finished before Tensorlake stops
    being Experimental. Nothing here argues for dropping the direction.
  - I recommend continuing once the other half of this launcher work has landed, because it changes the same parts of
    the launcher. That is the queued plan `sandbox-template-places`, which makes templates and remembered defaults treat
    a Tensorlake account and a container host alike. Then hold one planning sitting that starts from the layout of
    Settings → Tensorlake, since the new button sends people straight to that page. Two smaller pieces look ready to
    plan on their own: removing the second API key form from Settings → Credentials, and dropping Add host's warning
    about creating an SSH key when one already exists. The wizard itself should wait until you have picked the layout.

## The PRs

- [#6075](https://github.com/scode/farhelm/pull/6075/changes): Save as template for a new sandbox or container. It also
  adds the missing test that the save panel says why it left a host out, which closes that item in the review queue.
- [#6083](https://github.com/scode/farhelm/pull/6083/changes): New sandbox listed before setup, and the setup line in
  place of the registration command.

## Checks

Run now, and passed:

- `cargo nextest run -p farhelm-gui --lib`, with both PRs in: 5169 passed, 4 skipped because they are marked to run only
  on request (recorder run `28634485-9cae-466d-9642-8b18ea7fe3ee`). After that run only spec text changed.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and `cargo fmt --all -- --check`.
- The screenshot comparison, updated in full once per PR (recorder runs `fc790751-3ebb-40b8-8401-4acf937f85fd` and
  `a7eff6ff-c9cf-4c75-963e-11f71da8ad74`). Only pictures these PRs were meant to change differ, and one scene is new:
  New sandbox before setup. I looked at them and published them as the new reference pictures. After the last wording
  change I compared every launcher picture again, and none differed (`e40106a2-275e-4ea4-a28e-17055f60b906`). I did not
  compare them again after the later focus fix, because it draws nothing differently.
- `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py`,
  `releasing/check-changelog.py format`, `scripts/todo-picker.py check`, and `dprint check` on the edited Markdown.

Earlier runs failed while I was writing the tests:

- Two failures were real problems that this work had introduced, and neither reached main. One was the Enter after a
  finished build, described above. The failing run is `ea0ad6d2-8c79-426d-ae92-6eb060ec5ac5`. A later test showed the
  same problem when the build finishes behind Settings (failing run `0aea727a-6a6e-42a2-b7be-22a1cb7c2b44`). Both are
  fixed, and the full run above passes.
- The other failures were mistakes in new tests, or a test that expected the old menu
  (`ea0ad6d2-8c79-426d-ae92-6eb060ec5ac5`, `dec81c27-f2aa-43e9-88b5-0c046c48637e`,
  `bb9502a1-9e7d-4e85-9aab-9706e8ff6c74`).

Reused: nothing.

Skipped:

- Server, installer and end-to-end tests, because only the desktop app changed.
- A run against a real Tensorlake account, because the setup line and the menu only use answers the server already gave,
  and nothing about building or launching changed. The tests use stand-in answers.

## Review gate

- The code reviews (a fresh Opus reviewer at high effort each time) found no behavior that breaks the plan. They had
  five findings on the first PR, all fixed, and six on the second. Of those six, five are fixed. The sixth is Build
  snapshot getting focus after setup, described above, which follows the plan. The fix for a build that finishes behind
  Settings came later and got its own review, with four small findings, all fixed. The fixes from these reviews were
  tested but not sent through another code review.
- The spec-compliance review checked each PR, then both together, then each later set of fixes on its own. It found that
  the rules did not yet fully say where focus goes after a finished build, and that two test references were missing.
  All of that is fixed. The last review, of the fix for a build that finishes behind Settings, found the code right and
  asked for clearer summaries of two rules. I made those two edits with the reviewers' wording and checked them myself.
  No finding needed a decision from you.
- The user-facing text review asked for three wording fixes, all applied. The reminder now says Farhelm can't check
  whether the key is registered, not whether the command was run. The save checklist says "new sandbox" or "new
  container" where it said "environment".

### Landing

#### What else landed

This plan landed together with `remove-session-parent-tracking` (#6086, #6087), which removes the record of which
session started another. The two don't affect each other.

While this plan was being built and waiting to land, main gained thirteen other changes. Two of them come close to it:

- **Agent names (#6069)** reworded messages in the launcher. That and this plan each changed how the launcher looks with
  New container chosen, so neither side's reference picture of it was right any more.
- **The configuration import fixes (#6070)** refuse a launch or snapshot build that an import has overtaken. They work
  in the helm, and the launcher shows the helm's reason as before. A template saved from a new sandbox names its recipe,
  so if an import removes that recipe, the template can't be used, as with templates made by hand.

The other eleven are the advice after a refused link click (#6071), the Guarded `/clear` (#6072), the reason why a
permission request can't be answered yet (#6073), the note about returned prompts (#6074), the tunnel changes (#6076 to
#6079), Git using a host's GitHub token (#6080, #6082) and a change to the release tests on Macs (#6088). None of them
touches the launcher or templates.

The other conflicts were bookkeeping: finished entries in `TODO.md`, and the history of the written rules, where every
entry is kept.

#### What the landing fixed

I rendered the reference pictures of the launcher with New container chosen again, looked at them and published them.
They show both changes: the new wording and the Save as template button. The landing changed nothing in the plan's code,
rules or on-screen wording.

#### The landing's review

Two reviewers shared the written rules between them, checked the rebased plan and read its code and tests for bugs.
Neither found a broken rule. One noticed the outdated pictures, which I was already replacing. The other independently
found the focus problem that the executor describes under "After setup, focus can move to a control where Enter costs
money", and no other bug. They worked by reading and ran no tests.

They also looked at the change to the keyboard focus rule that you had confirmed, which the plan did not list. Both
accepted it, because focus still never leaves the dialog. As the executor says, you can ask for the old rule back.

#### Leftovers

- **When you come back from Settings and the setup line goes away, focus still moves to the closest control, where Enter
  can cost money.** It can start a billed snapshot build without asking. Or, if every recipe has a snapshot and you
  turned off the question before creating a sandbox, it can create a billed sandbox. The executor left it because the
  plan you approved asks for the closest control, and I left it for the same reason. I agree with the executor's
  recommendation to send focus to **Open Settings → Recipes** instead. The reviewer who found it again sketched the fix,
  and it is small, because the same handling already exists for a finished build. It needs your word because it changes
  what you approved.
- The outdated sentence on the start-a-session docs page waits for the next docs refresh. The executor left it because
  code plans don't edit those pages.
- The executor's suggestions for the next step of the sandbox work are yours to decide. The plan
  `sandbox-template-places`, which the executor recommends doing first, was waiting for this one and can now start.
- With both keys ready but no recipe yet, New sandbox shows an empty Recipe menu, and nothing there leads to Settings →
  Recipes. A reviewer found this by reading the code. I left it because it was already so before this plan, and the plan
  didn't ask for it. It would fit the setup wizard that the executor's next step describes.

I left nothing else over.

#### Checks

Checks run now, on Linux, on both of this round's plans together, rebased. The tests and `cargo clippy` ran on the test
worker (Linux on arm64), on commit 240dedff, everything else on the development machine. After the worker's run started,
the two new reference pictures of the launcher and the entry in the review queue changed, and main gained #6088, which
only changes the release tests on Macs and their instructions. Farhelm's own code is the same as what the worker tested,
though its commits on main have other ids.

- All unit tests of the messages between the helm and a host, the helm, the supervisor, the `farhelm` command and the
  test stand-ins,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-helm-client -p farhelm-supervisor -p farhelm-fixtures -p farhelm --lib --bins`;
  5329 passed, and the 15 others are ignored by design (run 833414e7-10aa-4428-9b4c-33a470bace39). They include the
  upgrade that deletes the stored parents and the checks of the stored retry forms. Three of the 5329 count as passed
  but checked nothing, because they didn't find a built `farhelm` program where they look for it: installing Farhelm on
  a host over SSH, installing it on the same machine, and uninstalling while a terminal is running. They did that before
  these plans too, and neither plan changes installing or uninstalling.
- The tests of the `farhelm spawn` and `farhelm agent` commands,
  `cargo nextest run --locked -p farhelm --test spawn_cli --test agent_cli`; 70 passed (run
  b83721b6-e1c4-48d9-82a9-14580bce3a8a).
- The end-to-end tests of session listings, requests from agents, new sessions, retries, stopping and restarting,
  checkouts and launch settings, `cargo nextest run --locked -p farhelm --test e2e` limited to those; 179 passed (run
  4d3a4862-1051-46a6-a7bc-4f44f66c0fd3).
- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5182 passed, and the 4 others
  are ignored by design (run aa694fad-2087-48ad-a1cc-809fb49e2a0a).
- The tests of the desktop package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  f89b8a52-93f0-4557-acd0-d99eaeb381a6).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`. A first run that renders every picture again
  (run 34bb74db-7f44-4deb-8278-2fef07592765) showed differences only in the launcher with New container chosen. After
  those two pictures were published, all matched (run 1c76c5b2-c802-49a9-a426-63c3fc97dd99).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too, those that main's last change could affect again after it: `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`
  and `dprint check` (Markdown formatting) on the documents that the plans change.

Reused: the executors' reviews of the on-screen and command-line wording. The rebase left the words of both plans
unchanged.

Skipped:

- A real Tensorlake account, as in the launcher plan's report. The tests use stand-in answers.
- The end-to-end tests of areas that neither plan changes, such as terminal tabs, tunnels and file transfers, and the
  desktop app's end-to-end smoke test. The app's unit tests and pictures cover what the launcher plan changes there.
- The installer's tests. Neither plan changes the installer.
- A Mac. Nothing in either plan depends on the operating system.
- On-demand CI. Landing does not require it.
