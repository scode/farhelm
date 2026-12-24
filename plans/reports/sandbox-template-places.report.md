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
