## What this was about

Farhelm can create a new environment for a session in two places today: as a sandbox in your Tensorlake account, or as a
container on one of your hosts. Much of the shared code still treated that as "a container host, or else Tensorlake". A
third provider would have meant finding every such spot by hand. Your TODO entry named a few of them: how templates
check where they start, how New container remembers its last host, what an agent gets when it names a recipe but no
container host, and three checks that named Tensorlake in code for every provider: for the SSH key before an agent
starts a sandbox, when an agent tries to remove a sandbox host, and when someone sets up an unfinished sandbox as an
ordinary SSH host. This is the second half of the launcher wave in the disposable environments and Tensorlake effort.

One of these was a visible problem. When an agent ran `farhelm agent create --recipe NAME` for a recipe that only runs
in a container and left out `--container-host`, Farhelm took it as a request for a Tensorlake sandbox. Without a
Tensorlake API key, it answered "No Tensorlake API key is saved in Settings → Tensorlake". The agent could then ask you
to set up a billed account that can't run that recipe. With a working account, it said that the recipe's base "does not
support that kind of environment". Neither answer said what the agent had left out.

At planning you decided that Farhelm keeps refusing in this case, instead of picking a container host itself, and that
the refusal says how to fix it.

It now does. The agent reads:
`recipe "NAME" cannot run in a Tensorlake sandbox. To run it in a container, name the host with --container-host, using a name from farhelm agent hosts. Nothing was started.`
The refusal comes before any approval card, whether or not Tensorlake is set up. The command's help and the instructions
Farhelm gives to agents now say that such a recipe requires the flag.

The other spots now get their answer from one place per provider, so for most of them the compiler points a developer
who adds a third provider to it. The spots I met and left are listed below. This part of the work isn't meant to change
what anyone sees, except for the two host setup refusals described in the next section.

## Things you should know

- **The new refusal covers only `--recipe`.** A template can still send a container-only recipe to a Tensorlake sandbox,
  for example when the recipe's base was changed after the template was saved. The agent then gets the old answers, the
  missing API key first. The plan kept that on purpose. No TODO entry records it, and I don't think it needs a follow-up
  unless you see it happen.
- **Setting up an unfinished sandbox or container as an ordinary SSH host gets a different refusal, but you will rarely
  see it.** Add host in the app normally stops first, because the host is already in your list, and says to set it up
  again from its menu in Hosts. The changed refusals come from the helm behind it, for example when the host was added a
  moment ago and the app's list doesn't show it yet. Both cases were refused before too. They now use the words that
  Update already showed, as the plan asked:
  - For a sandbox: "initial Tensorlake setup has not passed the supervisor state check; run setup again to continue".
    The old words also said to do that from the host's row.
  - For a container: "initial container setup has not passed the supervisor state check". This doesn't say what to do.
    Before, the container's internal name was refused as an unusable destination. I left the words as they are, because
    adding a next step would change Update's message too.
- **Agents still can't remove a sandbox host, and still can't start a sandbox while Farhelm's SSH key isn't ready.**
  Both refusals come before any approval card, with the same words as before.
- **New container still remembers the last container host you used, and nothing is lost on an upgrade.** Farhelm stores
  it as before. Only the form in which the app receives it has changed.
- **Two rule texts differ a little from the plan you approved.** The sentence you confirmed word for word is in the
  rules as you confirmed it. The one-line summary of the same rule now mentions the new refusal too. The plan had said
  that the summary would stay, but the spec review found it incomplete without that. The other is the rule on which
  places a caller must list when it applies a template. The plan asked this only of callers that create a new
  environment. An ordinary create needs the full list too, because one template can name a sandbox and a later one can
  replace it with a host. The code already followed the wider rule, so the text now says that.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Shared code that still assumes the two providers.** I left these because the plan put existing storage out of its
  scope, or because they only matter once there is a third provider. The effort brief already puts off the hosts table
  and the recipe addresses until then. The other items are recorded only here.
  - A recipe's saved build state has fixed fields for Tensorlake and a list of container hosts. The code that lists
    where a recipe has something built, or is being built, names those two directly. The compiler would point to code
    beside these two lists, but not to the lists themselves. If they were forgotten, deleting a recipe would not stop
    for something a third provider still has built, and Settings → Recipes could stop showing it once the place is gone.
  - The last container host has its own database column. A second provider with several places to choose from would need
    its own storage.
  - The hosts table has columns for each provider, and the table and web addresses for recipes still have Tensorlake in
    their names, although containers use them too.
  - The new refusal itself names a Tensorlake sandbox and `--container-host`. That is deliberate, because without the
    flag the command means a Tensorlake sandbox. A third provider would need a decision about what the command means
    then.
- **The effort: continue, but don't generalize further until a third provider is really planned.** The parts of the
  launcher, templates and agent commands that this plan touched now treat both kinds of place alike, and that took no
  new setting, flag or database change. This closes the launcher wave once it has landed. Nothing I saw argues against
  the direction.
- **What to plan next for the effort.** The next wave is the Settings tabs, the Tensorlake setup wizard, and taking
  Tensorlake out of Experimental. This plan taught nothing new about how those should look, and the remaining spots
  above don't stand in their way. I mostly agree with the report of `sandbox-launcher-polish`, the first half of the
  launcher wave:
  - Two small pieces are clear enough to plan now, as separate plans in one sitting: removing the second API key form
    from Settings → Credentials, and dropping Add host's warning about creating an SSH key when there already is one.
  - The tabs and the wizard need a decision from you first: tabs, a wizard, or both. I recommend a separate sitting for
    that, starting from the layout of Settings → Tensorlake. The earlier report would plan the wizard only after you
    have picked the layout. I think both fit in one sitting if you pick the layout at its start.
  - Leaving Experimental should be its own last step, after you have said what must work first. I recommend that a full
    run against a real Tensorlake account is part of that, because this plan had none.

## The PRs

- [#6091](https://github.com/scode/farhelm/pull/6091/changes): every template is checked against one list of the places
  that exist, and New container's default host comes from the same kind of list. Nothing visible changes.
- [#6092](https://github.com/scode/farhelm/pull/6092/changes): the refusal that names `--container-host`, the help and
  agent instructions, and the three checks that named Tensorlake. It also has the changelog entry and removes the TODO
  entry.

As you decided, there is no separate release note.

## Checks

Run now, through the test recorder, all without a failure:

- The template rules, agent requests, launches, preferences, sessions, launch history and configuration export, on the
  final version: 720 tests,
  `cargo nextest run -p farhelm-proto -p farhelm-helm --lib -E 'package(farhelm-proto) | test(agent_requests::) | test(agent_launch::) | test(launches::) | test(preferences) | test(sessions_tests) | test(environment_history) | test(config_bundle)'`
  (run `8e6f7fda-5676-4618-996e-6a2f39dcf96e`, and `f7a48c94-f286-42f7-a354-534ab24291c0` with only #6091 in).
- Agent requests, host setup, Tensorlake, environments and launches with both PRs in: 1002 tests,
  `cargo nextest run -p farhelm-helm --lib -E 'test(agent_requests::) | test(provisioning::) | test(tensorlake::) | test(environment::) | test(launches::)'`
  (run `34a49953-b2e3-44e4-9249-1ba6840db1e7`). They include the new test of the refusal, with and without a working
  Tensorlake account. Three of the 1002 skipped themselves because the `farhelm` program wasn't built yet; the next run
  covers them.
- The `farhelm` command's own 159 unit tests and those three, on the final version: 162 tests,
  `cargo nextest run -p farhelm -p farhelm-helm --lib --bins -E 'package(farhelm) | test(preserve_an_operable_session) | test(local_provisioning_and_update_preserve_a_running_session) | test(uninstall_stop_ends_a_live_terminal_host)'`,
  with `FARHELM_TEST_BINARY` naming the built program (run `1706ca84-66df-4071-9f39-fa054a672506`). Two of the three use
  a throwaway Farhelm on the test machine: one installs, updates and removes it over SSH to the machine itself, the
  other puts it there and updates it directly. The third checks that the stop step of an uninstall ends a running
  terminal. So ordinary host setup still works after the change to its check. An earlier try (run
  `f5c77ba8-3087-4a10-8846-45bb036ed55a`) also passed, but one of the three skipped itself again and the other two
  weren't selected, so I don't count it.
- The tests that run the built `farhelm agent` command, including one that checks that the instructions print and name
  every command, on the final version: 54 tests, `cargo nextest run -p farhelm --test agent_cli` (run
  `5140d0c3-ab27-4de4-bd81-be9f57f8b5d4`).
- The app's launcher, templates and environments, on the final version: 1268 tests,
  `cargo nextest run -p farhelm-gui --lib -E 'test(launcher::) | test(templates::) | test(environment)'` (run
  `7d3be06b-55bf-4659-8446-1ced340ff0ab`, and `d1540c1c-5c64-4aa7-b12e-7debcce9b2bf` before the review fixes).
- The comparison of all the app's reference pictures, on the final version, `python3 scripts/check-gui-goldens.py`:
  nothing looks different (run `8f7a95c9-dc6c-48c3-bace-75488460d191`).

Every selection above was run on the final version except the second (run `34a49953-b2e3-44e4-9249-1ba6840db1e7`). After
that run, only comments, rule text, the help and agent instructions, and the test of the help changed.

Run now, outside the recorder, so without run ids:

- Eight deliberately broken versions of the changed code, among them no refusal for the missing flag, no check for the
  SSH key, and an unguarded host setup. The tests caught all eight.
- `cargo clippy` with warnings as errors on the four affected crates, `cargo fmt --check`, the test sleep check, the
  changelog format check, the TODO list check and `python3 -B scripts/spec-for check`: no errors.

Reused: nothing.

Not covered: nothing was tried against a real Tensorlake account or with a real container. The tests use stand-ins for
both.

Skipped: the server's end-to-end tests and the tests of `farhelm spawn`, because `farhelm spawn` didn't change and the
tests above cover the changed refusals and launches. The app's end-to-end smoke test, because no screen or control
changed and the app's own tests cover the default host. Also the installer tests and the tests on real CentOS hosts,
because this work changes neither the installer nor what is installed on a host.

## Review gate

- Code review (a fresh Opus reviewer at high effort for each PR): no defects in the behavior. For #6091 it had two small
  findings, about a test that didn't check its own starting point and the layout of some comments. For #6092 it had
  three, all about wording, one of them in the agent instructions. All five are fixed. The fixes weren't sent back to
  the reviewer.
- Spec-compliance review: no behavior was found to break a rule, and nothing needs your decision. #6091 took three
  passes. The first corrected the rule on listing places described above, and all three added missing links between the
  code and the rules it carries out. The review of #6092 found the incomplete summary described above, and a commit
  message that wrongly described the old behavior for unfinished containers. Both are fixed. Four new reviewers then
  read both PRs together and found nothing to fix. After that, only the help and instruction wording from the text
  review changed.
- User-facing text review: two findings, both about the wording of the new flag requirement, in the help and in the
  agent instructions. Both are fixed, with small changes to the suggested words. The new words weren't reviewed again. A
  test checks the new words in the help, but none checks the ones in the instructions.

### Landing

#### What else landed

This was the only plan in its round. While it was being built and waiting to land, main gained five other changes. One
keeps a session whose failed start couldn't be cleaned up (#6090), and has nothing to do with this plan. The other four
add buttons, and one menu entry, that take you from a message to the setting it is about, in Settings or in a host's own
settings (#6089, #6093, #6094, #6095). One of them changes the launcher near the places that this plan reworks: when
Settings closes, the launcher checks again whether what it complained about is fixed. That still works: the check
doesn't affect which places the launcher offers, and the app's tests pass with both changes in.

The app tests and the picture comparison in the report are from before those changes came in. The ones under Checks
below are from after.

#### The landing's review

Four reviewers shared the written rules between them, checked the rebased plan and read its code and tests for bugs.
They found nothing that has to be fixed, and nothing in the rules that needs you. They worked by reading and ran no
tests. The landing changed nothing in the plan.

They looked specifically at whether something that worked before could now be refused. They found no such case: a recipe
without `--container-host` is refused only if it can't run in a Tensorlake sandbox, and such a launch was refused before
too, only with a less helpful message.

#### Leftovers

Two older problems are close to this plan. Both are in the review feedback queue already, and I left them because the
plan doesn't set out to fix them:

- **A template can start a container on a machine you didn't choose it for.** If a container host's address comes to
  lead to a different machine and you accept that machine for the entry, a saved template for a new container there
  still starts one, without showing anything first, and the recipe's credentials go to the new machine. New container
  also still starts on that host if it was the last one you used. Both need everything Farhelm had built on the old
  machine to be gone first. The queue has this in its highest bucket, because of the credentials.
- **The refusal of a mistyped recipe name is still vague.** The agent reads that "a flag" names an unavailable recipe,
  not that `--recipe` is the flag. The new refusal covers only a recipe that exists and can't run in a sandbox.

The executor's leftovers still stand:

- A template can still send a container-only recipe to a Tensorlake sandbox, and the agent then gets the old answers.
  The plan kept that on purpose.
- The refusal for setting up an unfinished container as an ordinary SSH host doesn't say what to do next. The executor
  left it because Update shows the same words, so both would change.
- A few places in the shared code still assume the two providers. The executor left them because they matter only once
  there is a third one, or because the plan left existing storage alone.
- Nothing was tried against a real Tensorlake account. The landing had none either. The report says the same about real
  containers. The landing did run the end-to-end test that uses them, and it passed, so starting and running a real
  container still works. That test doesn't use a template, `--container-host` or a container-only recipe, so those were
  still tried only with stand-ins.

The report also recommends what to plan next for this effort. Nothing in the landing changes that.

#### Checks

Checks run now, on Linux, on the rebased plan (commit cccd8935). The tests and `cargo clippy` ran on the test worker
(Linux on arm64), everything else on the development machine.

- All unit tests of the messages between the helm and a host, the helm, the supervisor, the `farhelm` command and the
  test stand-ins,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-helm-client -p farhelm-supervisor -p farhelm-fixtures -p farhelm --lib --bins`;
  5345 passed, and the 15 others are ignored by design (run c0f2f84a-d700-49b7-86c6-51ac31788e77). Three of the 5345
  count as passed but checked nothing; see "Reused".
- The tests of the `farhelm spawn` and `farhelm agent` commands,
  `cargo nextest run --locked -p farhelm --test spawn_cli --test agent_cli`; 70 passed (run
  5c2b3594-f016-412b-a321-8f0ed15c3025).
- The end-to-end tests of session listings, requests from agents, new sessions, retries, stopping and restarting,
  checkouts, launch settings and connections to hosts, `cargo nextest run --locked -p farhelm --test e2e` limited to
  those; 184 passed (run df0ad0d2-7b79-42f5-abd5-93c4d7d66895).
- The end-to-end test with real containers,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  1c6c5c5d-c902-4294-87ef-b7e59b80b482). A throwaway Farhelm builds a recipe, starts sessions in a new container on the
  same machine, pauses, resumes and deletes it. The agents in it are stand-ins.
- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5205 passed, and the 4 others
  are ignored by design (run e2073571-d39b-40f3-a9b2-b7404eecc4bf). The tests of the app's package,
  `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run 89af01c3-5436-489a-8508-667f508af67f).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all matched (run
  3a08dcac-987b-4d22-9a1c-0398469bcde1).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plan changes.

Reused, all from the executor's work on the plan before the rebase (delivered as 0a82363e). The rebase left the plan's
code and words unchanged:

- The three tests that skipped themselves here, because they didn't find a built `farhelm` program: installing Farhelm
  on a host over SSH, installing it on the same machine, and uninstalling while a terminal is running. The report's run
  1706ca84-66df-4071-9f39-fa054a672506 did run them. Main hasn't changed how hosts are set up since.
- The eight deliberately broken versions of the code, which the tests caught, and the review of the user-facing wording.
  Its two findings, in the command's help and the agent instructions, were fixed, and the new words weren't reviewed
  again.

Skipped:

- A real Tensorlake account. None was available.
- A real CentOS host and the installer's tests. The plan changes neither the installer nor what is installed on a host.
- The end-to-end tests of areas that the plan doesn't change, such as terminals and file transfers, and the desktop
  app's end-to-end smoke test.
- On-demand CI. Landing does not require it.
