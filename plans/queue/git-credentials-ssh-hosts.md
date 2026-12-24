# Git on a host uses the GitHub token chosen for it

## Goal

The maintainer's request, from `TODO.md`:

> **Configure `gh` Git credential helper on ordinary SSH hosts.** Support opting into configuring `gh` as the Git
> credential helper on ordinary SSH hosts (beyond `ssh-host-credentials`'s `GH_TOKEN`-only delivery), taking care not to
> clobber user-owned `~/.gitconfig` unexpectedly. Asked for by the maintainer while planning `ssh-host-credentials`.

Today a GitHub token chosen for an ordinary SSH host reaches Farhelm's sessions, terminal tabs and checkouts there as
`GH_TOKEN`. `gh` reads that variable; Git does not. A private HTTPS clone, fetch or push therefore works only if the
user has already set `gh` up as Git's credential helper on that host. The intent is that choosing the token is enough,
and that no file the user owns is written.

Acceptance criteria, on an ordinary SSH host with a GitHub token chosen:

- In a new session's terminal, a new terminal tab, a direct agent session and a managed checkout (visible clone, cache
  fetch and background spare), `git credential fill` for `https://github.com` answers with that token, with no `gh` on
  the host and no Git configuration by the user.
- `~/.gitconfig` and every other Git configuration file is byte-for-byte unchanged.
- A credential helper the user configured is not asked about github.com and is not given the token by
  `git credential approve`. For every other host it works as before.
- The token appears in no new place: not in the added variable, a command line, a launch record or a log.
- After a restart with a replaced token, Git uses the new one. With no token chosen, Farhelm adds nothing.
- An environment recipe host without `gh` clones private repositories over HTTPS, and host details no longer warns that
  `gh` is missing.

## Decisions already made

- **Automatic** (maintainer, 2026-12-23). Choosing a GitHub token for the host turns this on; there is no separate
  switch. The request says "opting into" out of care for `~/.gitconfig`. No file is written, so choosing the token is
  the opt-in.
- **The token chosen in Farhelm wins for github.com** (maintainer). The user's own credential helpers are skipped for
  that one host. If they stayed in the list, Git would hand the token to them after a successful use, and `store` or the
  macOS keychain helper would save it.
- **Environment recipe hosts get the same and lose the missing-`gh` warning; the `gh` setup stays there** (maintainer).
  Supervisors do not know their host's kind (R-PHRDP), so they add the settings wherever a token file exists. That makes
  the warning false.
- **Settings go in the process environment, not a file.** `gh auth setup-git --force`, which recipe hosts use, edits
  `~/.gitconfig` and replaces the user's github.com helper there. An `include.path` line would also edit the user's
  file.
- **The variable is `GIT_CONFIG_PARAMETERS`, not `GIT_CONFIG_COUNT`.** It is what `git -c` itself uses to pass settings
  to child Git processes. Its cost: Git does not document it, but its test suite covers this quoting form, mixing the
  two forms, and precedence over `GIT_CONFIG_COUNT`. The documented alternative failed in ways that matter here (checked
  offline with Git 2.43.0 and Codex 0.180.0; on 2.31 and later both work in the ordinary case):

  | Situation                                           | `GIT_CONFIG_PARAMETERS`                       | `GIT_CONFIG_COUNT`                                              |
  | --------------------------------------------------- | --------------------------------------------- | --------------------------------------------------------------- |
  | An agent filters variables named `*KEY*`, `*TOKEN*` | Only github.com login is lost                 | Every Git command fails ("missing config key GIT_CONFIG_KEY_0") |
  | A startup file exports its own `GIT_CONFIG_COUNT`   | Both apply                                    | Farhelm's settings are lost                                     |
  | `GIT_CONFIG_COUNT` is inherited                     | Left alone, both apply                        | Farhelm must renumber it                                        |
  | A tool adds `credential.helper=` through the count  | The token still works                         | The token is lost                                               |
  | Git older than 2.31                                 | Accepted by Git 2.17's parser (read, not run) | Silently ignored                                                |

  Codex applies that filter only when the user sets `ignore_default_excludes = false`.
- **The entries use the old quoting form**, `'key=value'` with one pair of quotes, which Git before 2.31 requires and
  later versions accept.
- **The helper needs no `gh`.** It is one line of `sh` that prints the process's own `GH_TOKEN`. If a user's startup
  file sets another `GH_TOKEN`, Git and `gh` both use that one.
- **macOS hosts need nothing special.** Apple's Git sets `osxkeychain` as a system-wide helper. Emptying the helper list
  for github.com skips it there, so the token is neither looked up nor saved in the keychain. This was checked with a
  stand-in helper on Linux, not on a Mac.
- **No protocol, database, settings or export change.** Running sessions keep their environment (R-GGTZ5). A host needs
  the ordinary Update first, because its supervisor adds the settings.

## Implementation outline

**The variable.** Two entries. Order matters: the first empties the helper list, the second adds the only helper. If the
inherited `GIT_CONFIG_PARAMETERS` is set and not empty, put it first, followed by one space. Otherwise the value is the
two entries alone, with no leading space: Git rejects one, and then every Git command fails.

```text
'credential.https://github.com.helper=' 'credential.https://github.com.helper=!f() { test "$1" = get && test -n "$GH_TOKEN" && printf "username=x-access-token\npassword=%s\n" "$GH_TOKEN"; }; f'
```

The `\n` are literal backslash-n for `printf`. The value has no single quote inside, so it needs no escaping. `printf`
is a shell builtin, so the token does not enter an argument list. Handle an inherited value as an `OsString`; do not
parse or decode it.

**`inject` adds it, everywhere.** `crates/farhelm-common/src/github_token.rs::inject` already sets `GH_TOKEN` in a
child's variable list, and the three host spawns call it after `host_child_env`: `service/core/host_launch.rs`,
`service/core/host_tabs.rs` and `service/core/direct_agents.rs`. Add the Git entries there, taking the inherited value
from the same list. `service/spare_builder.rs::run_guard` is the one place that sets `GH_TOKEN` itself, because it holds
a `Command` and not a list. Have it call `inject` with a list holding only the inherited `GIT_CONFIG_PARAMETERS` (from
`std::env::var_os`), then `command.envs(..)` with the result. Never pass it the whole environment: that would put back
what `background_guard_command` removed. A missing file still changes nothing (R-EWAC4), and an invalid one still
refuses the spawn. Checkout preparation already keeps Git configuration variables (`scrub_git_repository_environment`),
so nothing changes there.

**Environment recipe hosts.** A host without `gh` stops being a special case. The script in
`provisioning/backend.rs::setup_github_git` exits 0 when `gh` is missing, and the method returns
`Result<(), BackendFailure>`. In `credential_delivery.rs::apply_github_token`, delete the `if !available` block, so the
stamp is recorded as after any success. A `gh auth setup-git` that fails is still a warning. Keep the setup where `gh`
exists: it works today, programs that read Git's configuration files but not this variable still benefit from it, and so
does a recipe host whose supervisor has not been updated yet.

In the tests, `FakeBackend`'s `github_cli` flag becomes "the gh setup fails", returning a `BackendFailure`, and
`provisioning/e2e.rs` drops its `github_cli` (`fail_action` covers it).

**Out of scope:**

- A switch, a new field or anything stored.
- `gist.github.com`, GitHub Enterprise servers, plain `http://`, SSH remotes, and rewriting SSH URLs to HTTPS.
- The user's own SSH logins outside Farhelm.
- Making this work in programs that do not run `git`, such as tools built on libgit2.
- Removing `gh auth setup-git` from recipe hosts.
- Raising the token's precedence over a login Git uses without asking a helper: one in the remote's URL, `~/.netrc` or
  `http.extraHeader`, or given with `git -c`. Checked with Git 2.43 against a local server: each is sent first. A remote
  that the user's configuration rewrites to SSH does not use the token either.
- Keeping the missing-`gh` warning for a recipe host until its supervisor is updated. The helm would have to look at the
  supervisor's version for a short-lived case; the gap is accepted in R-JEW0T instead.

## PRs

1. **`feat: use a host's chosen GitHub token for git over HTTPS`**. These belong together: with only half of it, either
   a rule or the warning would be false.
   - Add the Git entries to `inject`, switch `run_guard` to it, and drop the missing-`gh` case. Correct the comments
     this makes false: the docs of `inject` ("Replace only this child's GH_TOKEN"), `apply_github_token` (the gh-missing
     warning and retry), the `setup_github_git` trait method in `backend.rs` ("False means gh is missing"), the renamed
     test, and `github_only_setup_delivers_only_to_the_host_before_attach` in `tensorlake_add_tests.rs`. The doc of
     `scrub_git_repository_environment` in `launch.rs` says configuration variables stay because they are user policy;
     add that they also carry Farhelm's own settings (R-XXXXX). The new comment on `inject` cites R-XXXXX and says only
     why the order of the entries matters and why there is no leading space.
   - Manifests: `implements_rules = ["R-XXXXX"]` in `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`, since
     `run_guard` decides whether a spare build gets the settings, and R-TJCEE added to the existing list in
     `crates/farhelm-common/CONTRACT.md`, since `inject` now decides whose login a managed clone uses. Add
     `"crates/farhelm-common"` to `depends` in the `CONTRACT.md` of `crates/farhelm-supervisor/src/checkouts` and
     `crates/farhelm-supervisor/src/direct_agent`: both use its token code through a re-export, which hides the edge
     from `spec-for check`.
   - Spec edits: every row under "Must change", the new rule R-XXXXX, and one `spec-lore/HISTORY.md` entry, headed
     (R-XXXXX, R-865TB, R-2DMB9, R-3241S, R-JEW0T, R-TJCEE) so that each counts as confirmed. It says that R-3241S lost
     its missing-`gh` warning and retry and that R-JEW0T accepts the gap before Update. The entry records that this
     supersedes the `GH_TOKEN`-only half of the 2026-12-08 decision and the 2026-12-10 wording of R-TJCEE, R-865TB and
     R-2DMB9, that R-JEW0T changes with it, why the environment was chosen over `gh auth setup-git`, and why this
     variable over `GIT_CONFIG_COUNT`.
   - Unit tests in `github_token.rs` that run the real `git` as a child with a cleared environment, a temporary `HOME`
     and `GIT_TERMINAL_PROMPT=0`; never change the test process's environment. Cover: `fill` for github.com with a
     generic and a github.com-specific user helper; `approve` not reaching a user helper that records its calls; another
     host still reaching it; an inherited value preserved, including one that is not UTF-8; an inherited empty value; an
     inherited `GIT_CONFIG_COUNT` still applying; no token in the variable; nothing added without a token file.
   - `e2e/github_checkouts.rs::a_host_checkout_clone_receives_the_managed_github_token`: have the `git` wrapper also
     record `git credential fill` for github.com, called through the real Git path so it does not recurse, for the
     visible clone, the spare and the replaced token.
   - `e2e/host_creates.rs::managed_github_token_is_fresh_for_agents_tabs_and_restart`: assert that agent and tab
     processes have the variable, that it holds no token, and that the launch record is unchanged.
   - `credential_delivery_tests.rs::github_without_gh_keeps_the_file_and_retries_only_the_unfinished_slot` keeps its
     shape with a failed gh setup in place of a missing `gh`. Rename it to say that, and every `enforced_by` line naming
     it except R-3241S's: it still proves R-64NN4, R-0FYHC and R-GEKT5.
     `stamped_claude_cleanup_gates_only_its_launch_environment` and the `github_cli` case in `tensorlake_add_tests.rs`
     (its missing stamp included) change the same way, with the new failure text.
   - `goldens/hosts.rs` uses the retired warning as sample text; use a warning that still exists and re-render.
   - `docs/github-checkouts.md`, "Repository caches": a host with a chosen token does not ask for credentials. "Launch
     and reuse": replace "Git uses the target user's credentials and ordinary configuration, including any HTTPS-to-SSH
     `insteadOf` rewrite." with "Git uses the target user's ordinary configuration, including any HTTPS-to-SSH
     `insteadOf` rewrite. It signs in with the GitHub token chosen for the host in Farhelm, or with the target user's
     own credentials when none is chosen."
   - A changelog fragment (`kind: changed`), and a short `website/docs-notes.d/` note: on the Manage hosts page,
     "private HTTPS clones use `GH_TOKEN` when your host's Git is already configured to use `gh`" is no longer true.
     That Farhelm never edits Git configuration on an SSH host still is. The note also names `using/start-a-session.mdx`
     (which says only sandboxes and containers use a configured token) and `using/tensorlake-sandboxes.md` (which
     credits `gh`'s helper alone).
2. **`feat: say that git uses an SSH host's GitHub token`**. Change `GITHUB_HELP` in
   `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` and its doc comment ("the token alone"), update affected
   goldens, extend PR 1's changelog fragment if needed, and remove the `TODO.md` entry. The new text: "Sessions and
   terminals on this host get this token as GH_TOKEN, and Git in them uses it for github.com over HTTPS instead of your
   own credential helpers. Farhelm does not edit Git's configuration files." The section's introduction ("won't touch
   your existing agent or Git configs") stays true and unchanged.

## Validation

- What matters most is real `git credential fill` and `approve` output from processes the supervisor started, plus a
  user helper that records what it was given. An assertion on the variable's text alone does not show that Git accepts
  it.
- Run the changed unit tests, the two named end-to-end tests, `crates/farhelm/tests/spare_builder.rs`, the credential
  delivery and Tensorlake add tests, and the GUI goldens the text changes. Check that the end-to-end output does not say
  `SKIPPED`.
- No test contacts GitHub or uses a real token.
- A Mac host with the real `osxkeychain` helper, and Git older than 2.31, may be out of reach on an unattended Linux
  session. Neither blocks the work: report them as not checked. If an old Git is available in a container the session
  may use anyway, run the unit tests' `fill` case against it.

## How to run this plan

This section is addressed to the session executing the plan. `plans/.agents/executing.md`, "Executing one plan", governs
claiming, pushing, blocking, delivering and closing; where it and this section differ, it wins.

**Checkout.** The goal runs inside a checkout of `scode/farhelm`: the nearest Git worktree or jj workspace containing
the session's working directory, with a remote that points at that GitHub repository. Confirm that first. If it is not
one, stop before anything else, write nothing, and say that the goal must be started from a checkout of the project.
Every repository path here is relative to that checkout's root.

**Working log and resuming.** The working log is `log.md` in the plan's record, `plan/git-credentials-ssh-hosts`. After
claiming the plan, `cargo xtask records path plan/git-credentials-ssh-hosts` prints the record's directory
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that log's
path. If the log exists, read it all, check it against the open PRs and the version-control state, and carry on from
there. If it does not, this is a fresh start. Record progress as it happens, and log every consequential design choice
as a `DECISION` entry with the alternatives considered.

**Execution mode.** No-workhorse. No unit of this work goes to a weaker model or a lower effort than the executing
session's own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active, this plan is the maintainer's instruction to stop it for this run. Sub-agents at the session's own model and
effort are fine where they finish the work sooner without costing quality, in separate worktrees or jj workspaces if
they could conflict; the executing session merges their results and owns the stack and every PR. Exempt from the rule
about models are the review gate below and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
spec-compliance review and the user-facing text review among them. A sub-agent whose model the harness cannot launch
natively goes through `scode-harness-shellout`.

**Resource watchdog.** Before the first delegation or build, start the `scripts/watchdog` script from the
`scode-build-goal` skill's own directory (path with symlinks resolved), and keep it running until the plan closes. Its
status file is `farhelm-plan-git-credentials-ssh-hosts-watchdog.json` in the parent directory of the executing checkout.
Resolve all paths to absolute ones when starting it.

- Run `watchdog sample --status <file>` with `--path` for the checkout, the home directory, `/tmp`, the status file's
  directory, the session's scratch directory, and any worktree or build directory on another filesystem. Keep the
  default 60-second interval and alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool first, then the sampler under a second
  Monitor, both at the maximum timeout, and re-arm both together when either expires. In Codex, run
  `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, and arm a fresh observer after each event. Then run
  `watchdog check --status <file>`.
- First prove the mechanism in each session on throwaway status files with `--interval 5`: `--synthetic-alert` must
  deliver an `ALERT`, a killed sampler must be reported as an exit, and `--stall-after 2` must produce `STALE`. If the
  harness has neither mechanism or it fails this test, log that, run the sampler as a plain background process, and rely
  on `check`. Never poll the status file on a timer. Without `deno` there is no watchdog, and launches wait until it is
  installed.
- Run `check` before every new workload and at natural boundaries. On a shortage, launch nothing new, remove worktrees
  and build output this run owns, stop the delegate most likely responsible, and resume only when `check` passes. On a
  monitoring failure, pause launches until monitoring is restored; stop a hung sampler before starting another.
- Record the monitor handles and paths in the log. A resumed session stops an earlier session's monitors (through the
  logged handles, or the `pid` in a status file whose heartbeat is fresh) before starting its own.

**Stack and PRs.** Build a linear stack of small, reviewable draft PRs with the `jjstack` skill, on `main@origin` or on
this plan's own open PRs when resuming, never on another plan's PRs. Bookmarks are
`plan/git-credentials-ssh-hosts/<nn>-<short-name>`. Do not rebase onto `main@origin` during the run or before delivery.
When a PR needs correcting, restructure it rather than adding a correction on top; that includes this plan's PRs from an
earlier run. Never mark a PR ready and never merge. Never edit `plans/`. Commit messages, PR text, changelog fragments,
documentation passes and validation follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and
validation", and the files they name.

**Review gate for every PR.** Before a PR is finished, have its changes reviewed by one fresh-context agent on Opus at
high effort (`opus`, `high`). This model and effort are the maintainer's explicit demand. The reviewer starts with none
of the executing session's conversation. Give it the checkout root, the PR's commit range, this plan file, a findings
file in the scratch directory, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, each with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
> version-control state.

When a PR changes tests or fixtures, also give it the full text of `.agents/test-authoring.md`. Resolve the findings
before moving on, and before launching a spec-compliance review of the same PR.

**Scope reassessment.** Before building anything that departs substantially from the implementation outline (a new
subsystem, persistent state, compatibility layer or protocol, a second mechanism for a job an existing one does, or a
generalization the outline does not plan), and before a third round of fixes to the same component, get a fresh-context
review at the session's own model and effort. Give it the request, the decisions, the outline, the current diff, what
would change and why, the simpler alternative ruled out, a findings file, and this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or version-control state.

**Unattended fallback.** Nobody is watching this run. Never ask the maintainer anything in conversation: no question
tool, no optional question, no offer of more work, no turn that ends waiting for a confirmation. Every fork goes one of
two ways:

- A routine choice within the agreed scope is decided, logged as a `DECISION`, and built. That includes dropping
  planner-invented machinery when the requested behavior and the rules still hold.
- A material expansion of scope, a weakened guarantee, a required behavior left out, or a rule change that needs the
  maintainer and that `## Spec compliance` or a `## Decisions` entry does not approve is a block
  (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish the independent work first. A review finding or
  a logged decision never authorizes one of these.

Things the maintainer should know and possible follow-ups go into the report as statements.

**Done.** The goal is achieved when every PR listed above exists as an open draft and has passed its review gate, the
stack together meets the acceptance criteria, the last code PR removes this plan's TODO entry, and the latest
`## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12), not part of the goal.

## Spec compliance

### Must honor

- R-YR3Z7, R-7TQEK, R-1N0VC: the token stays out of launch records, command lines, logs and host process environments;
  the new variable names `GH_TOKEN` and never holds its value.
- R-4Z3DG: Farhelm does not log credentials, proxy them or pass them as arguments.
- R-GGTZ5: running processes keep their environment.
- R-GNY02, R-AE7P0: choosing None removes only Farhelm's token file and edits no Git configuration.
- R-42X20: how a removed credential is withdrawn does not change.
- R-WTKZZ: delivery to an ordinary SSH host writes only Farhelm's private state files; nothing new is delivered.
- R-EWAC4: a missing token file changes nothing; an invalid one refuses the spawn with fixed text. `run_guard` still
  removes its artifacts on that path.
- R-EAJ19, R-JWNW2, R-X41BC: delivery and the private token file stay as they are, containers included.
- R-S8F1D, R-QXX9C, R-HK5RP, R-VFXDK: how a removed token is withdrawn, and what a take-over resets.
- R-KD6JX, R-JABXZ: snapshots include `gh`, and the preparer gets no token, settings or `gh` setup.
- R-BN9KY, R-JP9V3: bounded, redacted error output of a failed `gh` setup.
- R-JS9B1, R-0776A, R-A3JGM: a supervisor on the same protocol but an older build stays connected.
- R-9ZF76, R-EEYW6: a spare's single fetch and the build's scrubbed environment.
- R-9T9EZ: tests never edit the test process's environment.
- R-PHRDP: the supervisor does not learn or branch on its host's kind.
- R-NNCYK, R-20EX4: visible stages keep their order and prompt settings.
- R-T14D8, R-W02AG: checkouts keep the plain GitHub origin and stay independent.
- R-C1KZ2: the order in which a host child's environment is assembled.
- R-AHMF8: no agent configuration is edited.
- R-T0N58: a helper in the user's settings stays in place; it is skipped for github.com, not removed.
- R-569FE: what a user's own startup files set is their intent, including another `GH_TOKEN`.
- R-27A42, R-MVW53: the shared code stays in the common crate, without new Farhelm dependencies.
- R-64NN4, R-0FYHC, R-6X9Q3, R-B3HPR: how delivery slots are stamped and retried, and how warnings are ordered and
  shown. The first two cite the renamed test.
- R-A2BX8, R-KGEXY: sessions hold the new variable across updates, so its helper names no Farhelm path.
- R-BHMV9, R-Y8JWQ: no protocol bump is needed. No message changes, and the helm decides nothing from the new behavior.
- R-7PAXE, R-ZDHZA: the background build never prompts and runs only what it runs today.
- R-V7A8S, R-P0G71, R-VVXAA: the cache refresh and the spare fetch, which now sign in with the token.
- R-GQKEJ: nothing changes repository state implicitly.
- R-RCF9H: this does not extend to agent vendor logins.
- R-SMCM7, R-4DGJ9, R-F64VS: this replaces a maintainer decision. The maintainer approved the new wording below, and
  every dependent rule changes with it.

### Must change

All of these land in PR 1. "Maintainer: yes" means the maintainer approved the wording given here, word for word, on
2026-12-23. "Maintainer: no" means the edit follows directly from the settled behavior.

**R-XXXXX (new), `CONTRACT/environments-credentials.md`. Maintainer: yes.** R-XXXXX stands for this rule throughout this
plan. PR 1 mints its ID with `scripts/spec-for new-id` and writes that wherever R-XXXXX is cited.

- Summary: "While a GitHub token is chosen for a host, Git in the sessions, terminal tabs and checkouts Farhelm starts
  there uses it for `https://github.com` instead of the user's own credential helpers. Farhelm does this through those
  processes' environment, not a Git configuration file (recipe hosts' separate gh setup is R-2DMB9), and keeps Git from
  handing the token to those helpers to save. Logins that need no helper, helpers added with `git -c`, and supervisors
  not yet updated, are in detail."
- Detail, "### R-XXXXX: Git uses the chosen GitHub token": "Every process Farhelm gives its managed `GH_TOKEN`
  (R-865TB), a directly integrated agent's and a background checkout build's included, also gets Git settings in its
  environment. They make the process's own `GH_TOKEN` the only answer a credential helper gives for
  `https://github.com`. The settings hold no token. Git's other configuration keeps working, including helpers for other
  hosts, `gist.github.com` and GitHub Enterprise servers. The user's logins outside Farhelm are unaffected. Where the
  host has no token file, Farhelm adds nothing; a removed choice lasts there as long as R-42X20 says. A startup file
  that sets another `GH_TOKEN` decides what Git uses, as it does for `gh`." Then a second paragraph: "Accepted gaps: a
  login Git uses without asking a helper still comes first (in the remote's URL, `~/.netrc` or `http.extraHeader`), and
  a remote the user's Git rewrites to SSH does not use the token. A process that drops the settings, or a tool that
  resets Git's helper list itself, gets Git's behavior without them. A helper that a tool adds with `git -c` runs after
  Farhelm's: Git still uses the token, and hands it to that helper to save after a successful use. A process that keeps
  the settings but loses `GH_TOKEN` gets nothing from a helper for github.com, even where the user's own helper has a
  login. A supervisor from before this rule adds only `GH_TOKEN` (R-JEW0T)."
- `enforced_by`: PR 1's unit tests and the two end-to-end tests.

**R-2DMB9, `CONTRACT/environments-credentials.md`. Maintainer: yes.**

- Current summary: "On an environment recipe host, the first GitHub-token delivery configures gh's global Git credential
  helper for github.com without passing the token to that command; an ordinary SSH host gets only the token file, and
  Farhelm never runs that gh setup there."
- Proposed summary: "On an environment recipe host with gh installed, the first GitHub-token delivery also configures
  gh's global Git credential helper for github.com without passing the token to that command; an ordinary SSH host gets
  only the token file, and Farhelm never runs that gh setup there."
- Current detail: "The first GitHub-token delivery to an environment recipe host configures gh's own global Git
  credential helper for github.com, without supplying a token to that configuring command. An ordinary SSH host receives
  only the token file (R-865TB): Farhelm never runs `gh auth setup-git` there, so the user's own Git configuration stays
  as it is."
- Proposed detail: "The first GitHub-token delivery to an environment recipe host that has gh configures gh's own global
  Git credential helper for github.com, without supplying a token to that configuring command. This is in addition to
  R-XXXXX, for programs that read only Git's configuration files. An ordinary SSH host receives only the token file
  (R-865TB): Farhelm never runs `gh auth setup-git` there, so the user's own Git configuration files stay as they are,
  and Git uses the token through R-XXXXX alone."

**R-865TB, `CONTRACT/environments-credentials.md`. Maintainer: yes.** The summary stays.

- Current detail, last sentence: "On an ordinary SSH host, where Farhelm does not set gh up as Git's credential helper
  (R-2DMB9), a private HTTPS clone uses `GH_TOKEN` when the host's Git is already configured to use gh."
- Proposed: "The same processes' Git uses it for github.com (R-XXXXX), whether or not gh is installed."

**R-3241S, `CONTRACT/environments-credentials.md`. Maintainer: yes.**

- Current summary: "Environment recipe hosts without gh (older images or snapshots) still get the token file and stay
  usable, with a host-details warning that private clones need gh; the next connection retries."
- Proposed summary: "Environment recipe hosts without gh (older images or snapshots) get the token file, and private
  clones work there without gh once the host is updated (R-XXXXX); a missing gh is not a warning."
- Current detail: "Hosts created from reused images before recipes always built snapshots, and hosts using older
  snapshots, need `gh` installed for private HTTPS clones. If `gh` is missing, the token file is still installed, the
  connection remains usable, and host details warn that private clones need gh. The next connection or credential
  replacement retries the gh configuration. Ordinary SSH hosts get no gh configuration (R-2DMB9), so this check and
  warning do not apply to them."
- Proposed detail: "Hosts created from reused images before recipes always built snapshots, and hosts using older
  snapshots, can lack `gh`. Delivery then installs the token file, skips the gh configuration of R-2DMB9 and counts as
  complete. Installing gh later does not by itself run that configuration. Ordinary SSH hosts get no gh configuration
  (R-2DMB9)."
- `enforced_by`: review. The skip is one line of shell in the setup script.

**R-JEW0T, `CONTRACT/environments-credentials.md`. Maintainer: yes** (a new accepted gap).

- Current summary: "Existing processes keep their environment when the GitHub token changes; older supervisors ignore
  the token file and need setup or Update."
- Proposed summary: "Existing processes keep their environment when the GitHub token changes; older supervisors ignore
  the token file, or pass it on only as `GH_TOKEN` without R-XXXXX's Git settings, and need setup or Update."
- Detail, one sentence replaced. Current: "Older supervisors ignore the token file and need setup or Update before the
  token takes effect." Proposed: "Supervisors from before the token file ignore it and need setup or Update before the
  token takes effect."
- Added to the detail: "A supervisor from before R-XXXXX injects only `GH_TOKEN`, so Git there behaves as it did until
  Update. On an environment recipe host without gh, private HTTPS clones then fail until Update, with no host-details
  warning (accepted)."

**R-TJCEE, `CONTRACT/checkouts.md`. Maintainer: yes.** It says whose credentials a clone uses.

- Current summary: "The clone uses the constructed HTTPS GitHub URL with the target user's ordinary Git credentials; a
  Farhelm-managed GitHub token reaches it only as `GH_TOKEN` (R-865TB), on environment recipe hosts through the gh
  helper R-2DMB9 configures."
- Proposed summary: "The clone uses the constructed HTTPS GitHub URL with the target user's ordinary Git credentials,
  or, when a GitHub token is chosen for the host, with that token instead (R-XXXXX); the token reaches it only as
  `GH_TOKEN` (R-865TB)."
- Current detail: "The URL is built from the validated pair; Farhelm adds no credentials to the URL or Git's
  configuration, and a Farhelm-managed GitHub token reaches the clone only as `GH_TOKEN` (R-865TB). On an environment
  recipe host that token reaches Git through the gh credential helper R-2DMB9 configures, which holds no credential
  itself."
- Proposed detail: "The URL is built from the validated pair; Farhelm adds no credentials to the URL or Git's
  configuration, and a Farhelm-managed GitHub token reaches the clone only as `GH_TOKEN` (R-865TB). Git reads it from
  there through the settings of R-XXXXX, which hold no credential themselves."

**R-GEKT5, `crates/farhelm-helm/src/credentials/CONTRACT.md`. Maintainer: no** (module rule that follows R-3241S).

- Current summary: "On an environment host without a previous successful GitHub stamp, delivery runs
  `gh auth setup-git --force --hostname github.com`; a missing gh is a fixed warning, and a failure leaves the slot
  unknown or at its previous stamp. Ordinary SSH hosts never run it."
- Proposed summary: the same, with "a missing gh is a fixed warning, and a failure leaves" replaced by "a missing gh
  skips it and completes the slot, and a failure leaves".
- Current detail, second sentence: "A missing gh is a fixed warning after the token file is installed, and failure
  leaves the slot unknown or at its previous successful stamp."
- Proposed: "A missing gh completes the slot without a warning (R-3241S), and failure leaves the slot unknown or at its
  previous successful stamp."
- `enforced_by`: the renamed test, the rule's other current test
  (`github_delivery_replaces_on_push_and_removes_on_reconnect`), and `review` for the missing-`gh` skip, which no test
  exercises.

**R-210AQ, `crates/farhelm-helm/src/credentials/INTERNALS.md`. Maintainer: no.**

- Current summary: "On an environment host a successful GitHub stamp implies helper setup succeeded, so ordinary token
  replacements do not rerun it; on an ordinary SSH host it covers only the token file."
- Proposed summary: "On an environment host a successful GitHub stamp implies helper setup succeeded or gh was missing,
  so ordinary token replacements do not rerun it; on an ordinary SSH host it covers only the token file."

**R-N26NZ, `crates/farhelm-supervisor/src/launch/INTERNALS.md`. Maintainer: no.**

- Current summary: "Host agent, agent-host and tab spawns inject the GitHub token into the child spec's env after
  `host_child_env` and before the login shell, managed clone and launch shim; Restart reuses the agent seam."
- Proposed summary: the same, with "inject the GitHub token" replaced by "inject the GitHub token and its Git settings
  (R-XXXXX)". The detail stays true.

**R-B5V07, `crates/farhelm-supervisor/src/checkouts/INTERNALS.md`. Maintainer: no.**

- Current summary: "The guard reads the current GitHub token file into only its child command's environment, before its
  login shell; its persisted `BuildSpec` holds no secret."
- Proposed summary: "The worker that starts the guard puts the current GitHub token and its Git settings (R-XXXXX) into
  only the guard's environment, before the login shell; the persisted `BuildSpec` holds no secret." This also corrects
  who reads the file: `run_guard` does, not the guard.

**R-6VEA3, `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`. Maintainer: no.** The detail stays, and so does its
promise never to prompt.

- Current summary: "A background build uses the user's Git configuration, credential helpers and URL rewrites but can
  never prompt for credentials."
- Proposed summary: "A background build uses the user's Git configuration, credential helpers (except where R-XXXXX
  replaces them) and URL rewrites but can never prompt for credentials."

### Concern answers

- R-3BX7G (supervisor wire): no. No message, field or version changes. The child environment inside the existing
  `ChildSpec.env` and `AgentChildSpec.env` gains one entry.
- R-6D400 (terminal and agent host wire): no. Hosts already take an arbitrary environment list.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes, harmless. No format or default changes, but the recorded GitHub stamp can now also
  mean "gh was missing". An older helm reading it does nothing different, since it skips delivery on a matching stamp.
  R-KYHFQ stays true.
- R-QMPWJ (running sessions): no. They keep the environment they started with.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no wire or stored format changes. Until a host is updated, its older supervisor
  adds only `GH_TOKEN`. A recipe host without `gh` loses the missing-`gh` warning before that update (accepted,
  R-JEW0T).
- What survives a restart, or what a running session needs after an update: no. A running session gets the behavior at
  its next Restart.
- Installer, updater, bundle or release site: no.
- CLI surface, or what an agent sees in its terminal: no CLI change. The agent's environment gains a variable, and its
  Git can now authenticate to github.com.
- Outbound connection, credential flow, trust decision or destructive action: yes, a credential flow. Git in these
  processes now uses the token, which includes pushing if the token allows it. Contracts opened:
  `CONTRACT/environments-credentials.md`, `CONTRACT/security.md`, `crates/SHARED/agent-credentials.md`.
- Per-harness or per-provider branch: no.

### During execution

The spec-compliance review runs on every qualifying PR and on the whole stack before delivery
(`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11), and `.agents/spec-compliance-review.md`,
"Repeating a review", decides when it is repeated. Each edit under "Must change" is made in the PR named there. A rule
change this section does not list is a block if it needs the maintainer.

## Release note

No release note needed.
