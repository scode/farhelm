## What this was about

When you chose a GitHub token for an SSH host, Farhelm's sessions, terminal tabs and checkouts there received it as the
`GH_TOKEN` variable. The GitHub CLI (`gh`) reads that variable, but Git doesn't. So Git used the chosen token only if
the user had already set `gh` up as its credential helper on that host. Otherwise a private clone, fetch or push over
HTTPS needed some other login of the user's there, or failed. Your TODO entry asked for a way to set `gh` up as the
helper on SSH hosts without surprising changes to the user's `~/.gitconfig`.

At planning you decided that choosing the token is enough, with no extra switch. You also decided that for github.com
the token replaces the user's own credential helpers, and that sandboxes and containers get the same behavior and lose
the warning about a missing `gh`.

It now works that way. In every new session, terminal tab and checkout that Farhelm starts on a host with a chosen
token, Git signs in to `https://github.com` with that token. The host doesn't need `gh`, and the user has nothing to set
up. Farhelm passes the settings through the environment of the processes it starts. It adds no edit to any Git
configuration file, and the settings don't contain the token.

## Things you should know

- **A repository that worked before can now fail.** The token replaces the user's own helpers for github.com. If the
  chosen token has less access than the user's usual login, a repository that only the usual login can read now gives an
  authentication or "repository not found" error. The help text in an SSH host's settings says that the token is used
  instead of their helpers. The help in the recipe editor, for sandboxes and containers, only says that Git uses the
  token; it wasn't part of this plan. Choosing None brings the old behavior back in new sessions once the change has
  reached the host. A disconnected host, a sandbox or a container gets it at its next connection.
- **Git can now push with the token**, if the token's permissions allow it. That applies to agents as well.
- **It starts with new processes on updated hosts.** Running sessions keep what they have until they restart. A host
  needs its ordinary update first. Until then an SSH host behaves as before. A sandbox or container without `gh` still
  can't clone private repositories before its update, and no longer shows a warning about it. You accepted that gap at
  planning.
- **Some logins still come before the token**, also accepted at planning: one in the remote's URL, in `~/.netrc` or in
  an `http.extraHeader` setting. A remote that the user's Git rewrites to SSH doesn't use the token either.
- **A tool can still get the token saved.** If a tool starts Git with its own credential helper
  (`git -c credential.helper=...`), Git uses the token and then gives it to that helper to save. You accepted this at
  planning too. The helpers that the user configured don't get it.
- **Only github.com over HTTPS changes.** Gists and GitHub Enterprise servers work as they did before.
- **Farhelm still sets up `gh` as Git's helper on sandboxes and containers that have it.** That part is unchanged, and
  it does edit Git's configuration file there. Farhelm doesn't do it on SSH hosts.
- **The settings travel in a variable that Git uses internally but doesn't document** (`GIT_CONFIG_PARAMETERS`). If a
  later Git changed the variable's format, Git in these sessions could stop signing in, or every Git command there could
  fail, until Farhelm is updated. The plan chose it because the documented variable does worse today. For example, Codex
  can be set to remove variables with names like `KEY` or `TOKEN` from the commands it runs. With the documented
  variable, every Git command would then fail. With this one, Git only has no login from a helper for github.com,
  because the user's own helper is still skipped. You accepted that case at planning. The old Git 2.17.1 also accepts
  the settings, and it ignores the documented variable.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **A withdrawn token can still stay on a sandbox or container.** This is an older bug that was already in the review
  feedback queue as `highest`. It needs a host whose last successful delivery was None. Farhelm delivers a token, but
  its `gh` setup on the host then fails or times out. If you change the choice back to None before a later delivery
  succeeds, the token file stays, new sessions there keep getting the token, and Farhelm shows no warning. Git now uses
  such a leftover token too. This work fixed the simpler form, which happened on every sandbox or container without
  `gh`. That fix was checked by reading, not by a test. A token that an earlier Farhelm already left behind that way
  still stays until you choose a token for that host and remove it again. Execution left the rest alone because it needs
  its own fix to how Farhelm records a delivery, outside this plan, and narrowed the queued finding to it
  (`withdrawn-github-token-stays-after-failed-gh-setup`). I recommend fixing it soon, in its own plan.
- **Three docs pages are out of date until the next docs refresh**: "Manage hosts", "Start a session" and "Tensorlake
  sandboxes". Code plans don't edit those pages, so execution left a note for the refresh that says what changed on
  each.
- **Nobody has tried this on a Mac host with the real keychain.** Apple's Git sets up the keychain helper system-wide.
  The settings should skip it for github.com, so the token should be neither looked up nor saved there. Only stand-in
  helpers on Linux have shown this, and in this run they were set up in the user's own configuration, not system-wide.
  No Mac was available. I recommend trying one private clone on a Mac host before the release. It would also be the
  first one with a real token.

## The PRs

- [#6080](https://github.com/scode/farhelm/pull/6080/changes): Git uses the chosen token, on SSH hosts, sandboxes and
  containers. The missing-`gh` warning is gone. This PR carries the tests and all the rule changes you approved.
- [#6082](https://github.com/scode/farhelm/pull/6082/changes): the help text under the GitHub token choice in an SSH
  host's settings now says what Git does with the token. This PR also removes the TODO entry.

Execution made three small decisions of its own:

- The approved wording pushed the rules file on credentials over its size limit, so an exception is recorded for it.
- The end-to-end tests ask Git itself for its login, instead of only checking that the variable is there.
- A line in the test guide `docs/gui-agent.md` about the removed missing-`gh` test option is gone, which the plan didn't
  list.

As you decided, there is no separate release note. The changelog entry is there as usual.

## Checks

Run now, through the test recorder:

- The token code's unit tests, which run the real Git with a stand-in for the user's helper,
  `cargo nextest run -p farhelm-common --lib -E 'test(/^github_token::/)'`: all 5 passed (run
  `b34507b7-3f2d-447c-a51b-4fbb64436160`, after the review fixes; `97a45d7b-b0b7-44e8-9bfc-7bf16629f9b4` before them).
- The two end-to-end tests for this feature, which ask Git for its login in an agent session, a terminal tab, a
  checkout's clone and a clone prepared in the background, and again after the token is replaced,
  `cargo nextest run -p farhelm --test e2e -E 'test(/a_host_checkout_clone_receives_the_managed_github_token|managed_github_token_is_fresh_for_agents_tabs_and_restart/)'`:
  both passed (run `0b9bb96f-1cb6-48ee-a8d7-75a72d8ced67`, after the review fixes). Before those fixes they also passed
  together with all the background clone tests, 15 of 15 (the same command with `--test spare_builder` and
  `binary(spare_builder) or` in front of the filter, run `40bf9f7b-9385-4770-8e1d-4756bde08835`). Nothing was skipped at
  run time.
- Token delivery to hosts,
  `cargo nextest run -p farhelm-helm --lib -E 'test(/provisioning::credential_delivery/) or test(/provisioning::tensorlake_add_tests/) or test(/provisioning::e2e/)'`:
  72 of 72 (run `f97901e5-9b23-469d-a30b-fe1a36512794`).
- Adding Tensorlake sandboxes, `cargo nextest run -p farhelm-helm --lib -E 'test(/tensorlake_add::tests/)'`: 49 of 49
  (run `0786e12c-5fb4-4fa3-b5b5-d86354402a39`).
- All app pictures were rendered again for each PR, `python3 scripts/check-gui-goldens.py --update` (runs
  `9ef8cf60-76f9-43ab-b878-789b62db249c` and `b9cbc78b-2595-4ae3-b58a-85bdad6494b4`). Two scenes changed, each in light
  and dark: one used the retired warning as its sample text, and the other shows the new help text. I looked at them,
  and only the intended words changed.

Run now, outside the recorder, so without run ids:

- Ten deliberately broken versions of the changed code. The tests caught nine. The tenth let the helper also answer when
  Git asks it to save or erase a login. Git ignores the answer then, so nothing a user could see changes.
- The exact settings against Git 2.17.1 in a container: Git used the token, didn't pass it to the user's helper, and
  still used that helper for another host.
- The two lines of the `gh` setup script, run once by hand with an empty search path so that `gh` can't be found: they
  finish without an error.
- `cargo clippy` with warnings as errors on the five affected crates, `cargo fmt --check`, the test sleep check, the
  changelog format check, the TODO list check and `python3 -B scripts/spec-for check`: no errors, all on the final
  version.

After the test runs on #6080's final code, only rule text, the changelog entry and the queued finding changed there. The
delivery, Tensorlake and background clone tests ran before the code review. Its fixes touched only tests, and those
tests were run again.

Reused: nothing.

Not covered: no test runs Git inside an Antigravity (Farhelm) chat session. Those sessions get the settings from the
same code as terminal sessions, and the reviewers checked that by reading. No automated test covers a sandbox without
`gh`, as the plan chose. The check by hand above covers only the `gh` setup step there. No test contacted GitHub or used
a real token, because the plan ruled that out. So this run never cloned or pushed a real private repository: the tests
show which login Git would send, not that GitHub accepts it. They ran on a local test installation, not over SSH or in a
real sandbox.

Skipped: the app's end-to-end smoke test, the installer tests and the tests that set up real CentOS hosts. The app
change is one sentence, which the pictures show, and installing Farhelm on a host doesn't change.

## Review gate

- Code review (a fresh Opus reviewer at high effort for each PR): no defects in the product code. For #6080 it found
  four weaknesses in the tests. For example, the unit tests ran Git inside the developer's checkout, where that
  checkout's own settings could change the result. All four are fixed, and the tests passed again, but the fixes weren't
  sent back to the reviewer. #6082 had no findings.
- Spec-compliance review: #6080 was reviewed by three fresh reviewers, each with a third of the rules. They asked for
  one wording correction in two rule summaries, which was made and checked locally. Three new reviewers then went
  through both PRs together, on the final version: clean, and nothing needs your decision. They confirmed that the rule
  texts match the ones you approved word for word.
- User-facing text review: clean. It checked the new help text and the removed warning.

### Landing

#### What else landed

This was the only plan in its round. While it was being built and waiting to land, main gained ten other changes. Three
of them matter here:

- **Hosts must be updated before they connect.** The new tunnel limits (#6078) raised the version that the helm and
  hosts must share to 116. A host with any released Farhelm so far says 115 or less, so it shows **Needs update** and
  doesn't connect until you update it. The report says that until its update an SSH host "behaves as before", and that a
  sandbox or container without `gh` fails private clones without a warning in the meantime. In practice you will hardly
  see either, because such a host isn't connected. Only an unreleased build that already says 116 can still behave that
  way.
- **The higher open-file limit on Macs (#6077) added a list to a rule this plan also affects**, the one that a session
  behaves as if you had logged in over SSH. See the landing fixes.
- **The configuration import fixes (#6070)** changed one of the test files this plan changes. Neither affects the other.

The other seven are the wording of agent names (#6069), the advice after a refused link click (#6071), the Guarded
`/clear` (#6072), the reason why a permission request can't be answered yet (#6073), the note about returned prompts
(#6074) and the two other tunnel changes (#6076, #6079). None of them touches credentials or checkouts.

The only conflict was in the history of the written rules, where two plans had each added an entry. Both are kept.

#### What the landing fixed

These fixes change text only, not code.

- One written rule says that a session behaves as if you had logged in over SSH. While this plan was being built, the
  change to the open-file limit gave that rule a list of its deliberate exceptions. The list left out the credentials
  you choose for a host, and with them the Git settings that this plan adds. I added both (R-06JRG). This records what
  you approved and changes no behavior.
- An entry in the review feedback queue still listed a bug that this plan fixes: a token you had withdrawn stayed on a
  sandbox or container without `gh`. The entry now points to the case that is left, where the `gh` setup fails.
- The note for the next docs refresh said that a host you haven't updated keeps the old behavior. It now says that such
  a host shows **Needs update** and doesn't connect.

#### The landing's review

Three reviewers shared the written rules between them, checked the rebased plan and read its code and tests for bugs.
They found no bug, only the first two outdated texts above. Two more reviews then checked the corrections. The first
asked for a reference from the token code's written rules to the corrected list, so that whoever changes that code later
is shown the list. I added it. The second found nothing left to fix. I corrected the note for the docs refresh after
that. They worked by reading and ran no tests.

One of them looked specifically at who can get the token. Nothing goes beyond what you approved: the processes that get
the new Git settings are the ones that already got the token, the settings never contain it, and the accepted gaps are
written as you approved them.

#### Leftovers

- **One end-to-end test can pass for the wrong reason.** If a developer runs the test of checkouts from inside a Farhelm
  session on a host with a chosen token, the outer session's Git settings are already there. The test would then pass
  even if Farhelm stopped adding them. The unit tests and the test for sessions and tabs would still catch a break in
  the code that all of them share, but not one that affects only clones prepared in the background. I left it because it
  needs that unusual setup, and the run for this landing was outside any Farhelm session.
- **A Farhelm supervisor that a developer starts from inside such a session**, with no GitHub token of its own, now
  passes on the outer session's Git settings along with its token. Git there then uses the outer token for github.com. I
  left it because the token itself was already passed on before, and it only happens in a development setup.
- The executor's three follow-ups still stand:
  - A withdrawn token can stay on a sandbox or container after a failed `gh` setup. The executor left it because it
    needs its own fix, outside this plan. I agree with fixing it soon. It is older than this plan, but Git now uses such
    a leftover token too.
  - Three docs pages are out of date. Code plans don't edit them, so they wait for the next docs refresh.
  - Nobody has tried this on a Mac host with the real keychain, because no Mac was available. The executor recommends
    trying one private clone there before the release.

#### Checks

Checks run now, on the rebased plan, commit ec75625e. The landing's text fixes came after it and touch no code. The code
that landed is the same, though its commits on main have other ids. The tests and `cargo clippy` ran on the test worker
(Linux on arm64), everything else on the development machine.

- All unit tests of the token code, the helm and the supervisor,
  `cargo nextest run --locked -p farhelm-common -p farhelm-helm -p farhelm-helm-client -p farhelm-supervisor --lib`;
  4789 passed, and the 14 others are ignored by design (run e4fc17a2-c9e0-42f4-9f6f-93b9e5bc6d81). They include the
  plan's new tests, which run the real Git. Three of the 4789 skip themselves and check nothing: installing Farhelm on a
  host over SSH, installing it on the same machine, and uninstalling while a terminal is running. They did that before
  this plan too, and it changes neither installing nor uninstalling.
- The tests of clones prepared in the background, and the end-to-end tests of checkouts, new sessions, terminal tabs,
  restarts and Antigravity (Farhelm) chat sessions,
  `cargo nextest run --locked -p farhelm --test spare_builder --test e2e` limited to those; 141 passed (run
  ab38edf0-4d64-4e34-868e-760a8072f03e). They include the plan's two end-to-end tests. One of the 141 does nothing
  without zsh, which the test worker lacks. It has nothing to do with Git.
- The desktop app's tests of hosts and credentials, `cargo nextest run --locked -p farhelm-gui --lib` limited to those;
  817 passed (run 208a6a26-80d4-4237-85c2-4c8ef8295d0c).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all matched, the four that this plan changed
  included (run a857f700-3dfb-469d-9b73-0b8a3511b719).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too, again after the text fixes: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plan changes.

Reused: the executor's check of the settings with the old Git 2.17.1, its deliberately broken versions of the code, and
its review of the on-screen wording. The rebase left the plan's code and words unchanged.

Skipped:

- A real private repository or token, a Mac with its keychain, and a host over SSH, as in the report. The tests show
  which login Git would send, not that GitHub accepts it.
- Git inside an Antigravity (Farhelm) chat session, and a sandbox without `gh`. No test covers either, as the report
  says.
- The desktop app's other tests and its end-to-end smoke test. The plan changes one sentence in the app, which the
  pictures show.
- The installer's tests. Nothing in it changed.
- On-demand CI. Landing does not require it.
