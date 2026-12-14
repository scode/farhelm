### Since the last review

This plan was delivered three times before. Its third landing blocked on one question, which you have answered. Your
answer is now in the PRs, together with five small spec corrections the landing review listed. No PR was added or
dropped. The stack was rebased onto the latest main. The only conflicts were spec files where main and this plan had
both added lines, and nothing that landed since touches the code this plan changes. No code changed this round: only
specs, docs, the two release-note drafts and two code comments.

- **The blocked question.** A Guarded Codex session saved before 0.47.0-rc.6 (stable v0.46.0 and earlier, and 0.47
  candidates rc.1 to rc.5) has on-request approvals and the workspace sandbox in its saved command, but not Codex's
  automatic reviewer. This plan writes Guarded's settings into the per-session profile from the session's recorded
  Guarded choice, without reading the saved command, and the reviewer is one of those settings. So at such a session's
  next Restart or Replace, Codex's reviewer starts approving eligible actions that Codex used to ask the user about. The
  session looks exactly as before. That went against your 2026-12-11 decision that saved commands keep their old flags.
- **Your answer: accept it and document it.** No code changed. The rules on Guarded's flags and on the profile now say
  that older Guarded sessions without the reviewer flag gain the reviewer from the profile at their next Restart or
  Replace, instead of claiming that the saved command and the profile always agree. The spec history records your
  decision and says it narrows the 2026-12-11 one for those sessions only. The Codex docs page says it next to Restart
  and Replace. Two code comments that claimed the old flags and the profile always match now name the exception. Both
  release-note drafts say it:
  - this plan's Breaking entry adds that such sessions gain Codex's automatic review at their next Restart or Replace;
  - the earlier Guarded reviewer entry (written for 0.47.0-rc.6) used to end "Plain Restart and Replace keep the saved
    commands". It now says that Guarded Codex sessions started before that change also get the review at their next
    Restart or Replace, with a note to the release curator that this holds once both entries ship together.
- **The five corrections, no decision needed.** The rule on recording whether a launch got Farhelm's hook now says that
  for Codex the hook comes through the profile. The rule on which Codex folder gets the hook no longer reads as if
  Farhelm could fall back to the login shell's folder. The Codex profile rule's summary now points to the folders
  Farhelm's folder lookup (asking Codex where its configuration folder is) cannot see, such as a container wrapper's.
  The rule on the blocked-agent instruction now says the profile carries it for one launch. The supervisor now declares
  the Codex profile rule, so a later change to the code that enforces that lookup's time limit and output cap is checked
  against it.
- **What changed in each PR.** #5402: the five corrections and the three spec wording fixes from this round's review
  (see "Review gate"). #5406: the rules, comments, spec history and both release-note drafts for your answer. #5411: the
  Codex docs page.

### What this was about

Codex has deprecated its `-c` command-line overrides. Farhelm used `-c` for every Codex session it started or resumed:
for Guarded sessions' approval settings, for the reasoning effort and workspace trust chosen in the launcher, for the
conversation hooks that let Farhelm follow and resume conversations, and for a recipe's or host's custom API endpoint.
You decided Farhelm should stop using `-c` entirely. After this plan, Farhelm composes no Codex launch with `-c`;
sessions saved before this release keep their old command until it is composed again (see "Older sessions otherwise keep
working"):

- Guarded sessions start with Codex's own `--approve-for-me`.
- Everything else goes into a temporary profile file that Farhelm writes for each launch into Codex's configuration
  folder (the one `CODEX_HOME` names, by default `.codex` in the user's home folder). The file is named
  `farhelm-<session>-<generation>.config.toml` and passed with `--profile`. The user's own `config.toml` is never
  opened. The file is removed when the launch fails, on Restart and on Delete. A launch with nothing to override writes
  no file and passes no `--profile`.
- Guarded's settings are also in that profile, so a conversation started later in the session stays Guarded too.
- New launches refuse `-p` and `--profile` in Codex Custom permission flags, since Codex refuses a second profile.
- To find the folder Codex really reads, Farhelm runs the session's own wrapper and `codex` one extra time as
  `codex app-server --listen stdio://` and asks it. When that fails (Codex cannot be started, does not answer within 30
  seconds, or names no usable folder), the session does not start: it shows Error, with a message saying why and what to
  check. You chose that hard failure over falling back to the login shell's folder.
- The wire protocol goes to version 106. A host whose supervisor predates this release shows "Needs update" and must be
  updated before sessions start there, rather than silently launching Codex without effort, trust or Guarded's settings
  for later conversations.

### Things you should know

- **Custom commands set up as Codex sessions now need a `codex` on the login shell's `PATH` that answers.** Farhelm
  never reads a custom command's text, so for those it asks plain `codex` from the session's `PATH` where the folder is.
  Hooks are on by default, so nearly every such launch asks. Under your answer, a command whose plain `codex` is missing
  or does not answer now fails to start, even when the command itself runs Codex under another name or path
  (`/opt/codex/bin/codex {farhelm_args}`, `npx @openai/codex …`). Before this plan it ran with `-c`; under the fallback
  it would have run without the profile. I read your answer ("a probe failure must fail the launch") as covering every
  launch that asks, and the error, the docs, the release note and the specs say so. The alternative is not to ask for
  custom commands at all and always use the login shell's folder: such commands would start again, but a `codex` wrapper
  script on `PATH` that moves the folder would silently lose the profile there, which is the kind of silent loss your
  answer rules out for the launches that do ask. Two reviewers flagged this as worth your attention.
- **A wrapper that does not pass `app-server` through now fails every Codex launch that needs a profile.** That is the
  case your answer targets. The error names the subcommand to pass through.
- **The question has costs.** Each launch that needs a profile runs the wrapper prefix and `codex` twice, and Codex
  creates its own state files in the folder it is asked about. Codex runs a `git ls-remote` against GitHub every time it
  starts, so each such launch makes that request twice, once for the question and once for the session. The request is
  Codex's own, not a new kind of connection of Farhelm's.
- **A wrapper that runs Codex in a container or sandbox with its own Codex folder does not work with the profile.**
  Farhelm writes the file on the host, at the path Codex reports. So such a session either fails to start (the path is
  not writable on the host) or runs without the profile, with no sign beyond the existing notice that a Codex session
  reported no conversation about a minute after its first prompt. That includes, for a Guarded session, Guarded's
  settings in later conversations; the conversation the launch opens stays Guarded through `--approve-for-me`. Before
  this change the `-c` flags reached a Codex inside a container. The landing monitor accepted this gap on your behalf,
  and you confirmed its Guarded part. A custom command that sets `CODEX_HOME` in its own text likewise runs without the
  profile (accepted by the landing monitor). Farhelm never composes a custom command's permissions, so such a session is
  never Guarded; what it loses is the effort, trust, hooks and endpoint settings.
- **A trusted project's own Codex settings can override the profile**, Guarded's settings for later conversations
  included. You accepted that caveat at planning. No live Codex `/new` turn checked that later conversations keep
  Guarded's settings, because that spends vendor turns. Codex 0.177.4 was checked to load the three Guarded settings
  together with `--approve-for-me`, and to answer the folder question. Codex 0.172.0 is the oldest version checked to
  read the profile, but the folder question was checked only on 0.177.4. If an older Codex (0.172.0 to 0.177.3) cannot
  answer it, every Codex session on that version that needs a profile (nearly all, since hooks are on by default) will
  fail to start with the new error, where before it worked. Whether those versions answer is unverified.
- **A saved Custom `-p` or `--profile` now fails at Restart, as you accepted.** Codex refuses a second `--profile`,
  prints that error in the session's terminal and exits. The user fixes it once with "Replace with…". The changelog
  fragment carries your highlighted Breaking entry.
- **Older sessions otherwise keep working, with three narrowings.** Sessions started before this release keep their
  saved command, `-c` words included, through a plain Restart or Replace, but those launches now ask Codex for its
  folder too, so they also fail visibly when it cannot be asked. And a Guarded Codex session started before 0.47.0-rc.6
  gains Codex's automatic reviewer at that Restart or Replace, as you accepted (see "Since the last review"). Clone and
  "Replace with…" compose the new command. On a host that asks before YOLO launches, an agent's request to clone or
  spawn from any Codex session started before this release is refused, because those saved commands no longer match what
  Farhelm composes now. Using "Replace with…" on the session once composes the new command, after which agents can copy
  it again. The release note draft says so; the docs page on approving agent requests does not (see the follow-ups).
- **Leftover profile files.** A supervisor crash can leave a profile file behind in Codex's folder. As you decided,
  nothing sweeps them.
- **Codex's workspace trust is no longer visible in a session's saved command.** It used to show there only as a raw
  `-c {codex:trusted-cwd}` word. Farhelm does not promise anywhere that the session row shows trust, but users who read
  trust from the saved command lose that view.

### Open questions and possible follow-ups

- Confirm, or reverse, that custom commands keep asking plain `codex`. Keeping it (my recommendation): a custom command
  with no answering `codex` on the login shell's `PATH` fails to start with a clear error. Reversing it: those commands
  start again, but a `codex` wrapper on `PATH` that moves Codex's folder silently loses the profile. I recommend keeping
  it, because it matches your "fail, don't lose settings silently" answer.
- A live check that a `/new` conversation in a Guarded Codex session keeps Guarded's settings (one session, a few vendor
  turns), and a check of which Codex versions before 0.177.4 answer the folder question: any that do not would fail
  every Codex session that needs a profile (see "Things you should know").
- Mention in the launcher's Guarded hover and in the agent manual that Guarded Codex sessions started before 0.47.0-rc.6
  gain Codex's automatic reviewer at their next Restart or Replace. Both still say only that a plain Restart reuses the
  saved command, which stays true but no longer tells the whole story for those sessions.
- Show workspace trust on the session's summary card for every agent that has it.
- Mention on the docs page about approving agent requests that agents cannot copy Codex sessions started before this
  release on a host that asks before YOLO launches, until the session is relaunched with "Replace with…".
- Drift tests: when the user's shell startup files export `CODEX_HOME`, a drift run writes its profile into the user's
  real Codex folder rather than the private one the run sets up. The drift docs warn about this. A possible fix is for
  the drift run to set the private folder in a wrapper prefix, which runs after the shell starts; only a drift run,
  which spends vendor turns, can check it.
- Give Delete's removal of profile files a time limit, so that a slow filesystem holding Codex's folder cannot stall
  Delete and other actions on the same session.
- Farhelm takes the folder Codex reports as given. If Codex ever reported a folder whose name is not valid UTF-8 by
  replacing the bad bytes, Farhelm would create and write into that altered folder. Whether Codex does that is
  unverified; treating a reported folder containing a replacement character as no answer would rule it out.
- Spec tooling: the spec lookup script wrongly treats a test that mentions a Codex rule as code that implements that
  rule, so every change to the Codex end-to-end tests raises a false warning. Fixing the script would remove it.

### The PRs

- #5402 `feat!: carry codex launch settings in a per-session profile`: the supervisor's profile, the folder question and
  its failure, cleanup on failed launch, Restart and Delete, the specs, and the design-history records of your
  decisions.
- #5406 `feat: launch codex without the deprecated -c flag`: the launcher stops compiling `-c`, Guarded moves to
  `--approve-for-me` plus profile settings, Custom `-p`/`--profile` is refused, protocol 106, and the release note
  draft.
- #5411 `docs: describe codex's per-session profile`: end-to-end and drift tests, the Codex, wrapper, hook and sandbox
  docs.

### Checks

This round changed no code, only specs, docs, release-note drafts and two code comments, so the earlier test runs still
cover the code.

Run in this round:

- `cargo check -p farhelm-supervisor -p farhelm-helm -p farhelm-proto -p farhelm --all-targets` at each of the three
  PRs' heads after the rebase and again after this round's edits: clean.
- `cargo fmt --check`, `releasing/check-changelog.py format`, `dprint fmt` on the changed Markdown files, and
  `scripts/spec-for check` at each PR's head (no errors): all clean.
- The docs website build at the stack's top: 41 pages built.

Reused:

- From the previous delivery (before its landing blocked on the older Guarded sessions question), on this same code
  before the rebase:
  - `cargo nextest run -p farhelm-supervisor --lib` over the launch shim and the agent kinds: run b1e36192, 253 passed;
  - `cargo nextest run -p farhelm --test e2e` over the structured-launch, Codex identity, hook identity, prompting a
    running agent, host creation and containerized-session tests: run 62be939d, 100 passed;
  - `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings -A dead_code`: clean (clippy is not a
    recorded test run, so it has no run id);
  - `python -B scripts/check-test-sleeps.py`: 321 test delays, none without a stated reason.
- From that landing (the one that blocked on the older Guarded sessions question), which ran this same code rebased onto
  the main of that day:
  - clippy over the workspace, twice: clean apart from one unused function already on main (no run id);
  - `cargo nextest run` on the supervisor library (run 6342a4f0, 1995 passed), the helm library (run 9bc858e0, 2144
    passed), the protocol library (run ea30c0ac, 364 passed) and the desktop library (run 2405edd5, 4062 passed);
  - `cargo nextest run -p farhelm --test e2e` over the launch modules: run 0e30037d, 140 passed;
  - in all of those, no runtime `SKIPPED`.

The code is byte-for-byte the same as then apart from the two comments. What main gained since changes other code
(directly integrated agents, tunnels, settings, launcher wording); the rebase compiled cleanly at every PR, and the
landing monitor reruns the suites at landing.

Skipped: runtime tests this round, because no code behavior changed; the rebased combination with what main gained is
tested again by the landing monitor's runs at landing; the full workspace battery; the real-agent drift tests and a live
Guarded `/new` turn (they spend vendor turns and are opt-in).

### Review gate

Code review: no new code this round. The Opus 5.5 code review from the previous delivery stands.

Spec-compliance review: reviewed, then corrected locally. A full fresh review of the whole stack ran on the rebased
stack with this round's edits (five reviewers, one per group of rules). A full review was required because your answer
changes an approvals rule. Three reviewers found nothing to fix. The other two asked for three wording fixes to rules
this plan edits, none needing you, all made in #5402:

- the Restart rule's list of accepted cases where a Restart may lose the conversation did not include the Codex profile
  rule, which two neighbouring rules already list;
- the summaries of two Codex rules said a launch asks "Codex" for its folder, hiding that a custom command launch asks
  plain `codex` on the session's `PATH` (the first point under "Things you should know");
- the rule on what a launch's saved specification may hold named the profile only as the carrier of the blocked-agent
  instruction, not of the custom API endpoint's address.

These made the rules match details the review had already checked, and changed no rule routing, so per the review
procedure they closed without another review pass.

Recorded only, for your information:

- A recipe snapshot built with a Codex older than 0.172.0 will fail Codex launches until it is rebuilt. That follows the
  existing support policy.
- On a host that asks before YOLO launches, an agent cannot clone or spawn from a Codex session saved before this
  release. That is already in "Things you should know", and the reviewers suggested an optional test for it.
- If a user's shell startup files export `CODEX_HOME`, the drift tests' private Codex folder is overridden. The drift
  docs say so, and the drift sessions are deleted at the end, which removes their profiles.

### Landing

#### What else landed, and how it met this plan

Since this stack was last rebased, main gained two plans besides bookkeeping:

- config-export-import: Settings can export the helm's configuration to a file and import one.
- direct-agent-supervisor-lifecycle: how the supervisor deletes, stops, restarts and reclaims directly integrated agents
  (the Antigravity ACP agent), including at startup.

This plan was the only one in the round.

The rebase conflicted in two places, both resolved by keeping both sides:

- The docs site's map from pages to product areas: main and this plan each added an area to the Tensorlake sandboxes
  page.
- The list of the desktop app's screenshot references: main and this plan had each re-rendered the Codex settings page,
  main for its new "Export & import" entry in the Settings sidebar and this plan for its new trust wording. The landing
  rendered the page again on the combined code, checked that it shows both changes, and published those two pictures.

Everything else applied unchanged; a line-by-line comparison of each file's changes before and after the rebase found no
other difference. This plan moves the supervisor's protocol version from 105 to 106; main was still at 105, so no
renumbering was needed. Neither side changed a database schema.

The cross-plan review, the monitor's and an independent one, found no interaction:

- An imported configuration changes only later launches, like any other Settings change: each Codex session's profile is
  written when it launches. An imported template whose Custom permission flags carry `-p` or `--profile` imports, and is
  refused when it is used, with the same message as a template saved before this plan.
- Directly integrated agents never carry a Codex profile. Main's new startup reclaim of their hosts reads only host
  records, so the profile records this plan adds cannot disturb it.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in five shards. Four came back clean. The fifth asked for one fix in
this work. Your earlier decisions cover every rule this plan changes.

The fix: the module that holds the supervisor's per-agent knowledge now declared that it implements the whole Tensorlake
hosts product area, while its code affects only one of that area's rules: how a Codex launch authenticates to a recipe's
custom endpoint. Declaring the whole area would pull this module into the review of every unrelated Tensorlake change.
The landing narrowed the declaration to that one rule.

Three reviewers noted that the specs did not record your acceptance of the race between the home probe and the launch: a
wrapper or `codex` script that changes its behavior or `CODEX_HOME` between the probe and the actual launch. While an
executor held this plan, you told the landing monitor that this race is an accepted risk, not a reason to block or send
the plan back, and that a note citing your acceptance could be handled at landing. As you allowed, the landing added one
sentence on it to the Codex profile rule's detail and a design-history entry citing your instruction.

Both fixes went through a delta review, which came back clean.

So: reviewed, then verified via delta review.

The reviews recorded points that need nothing now:

- Your pending queue holds two items this plan affects. The review-feedback item about the Codex reviewer drift control
  is moot: this plan rewrote that drift check. The planned harness-tooling work (`maintainer-harness-tooling`, its PR
  12) means to relaunch that check with Custom `-a on-request -s workspace-write`, which would give no Guarded profile
  and fail the new check that Guarded's settings are in the profile. Both should be revisited before that plan runs.
- A custom command declared as Codex is checked by asking plain `codex` for its folder. That is the executor's reading
  of your decision that a failed folder lookup fails the launch, as the report says; the report recommends keeping it.
- The release note's caveats do not mention that a custom command launch which passes its own `--profile` besides
  Farhelm's now fails. The Codex docs page and the rules say so; the release curation may want to add it.
- Optional wording: the Codex profile rule's summary speaks of homes "the probe cannot see", where it means homes the
  profile cannot reach (the probe does see a container's home); a few rules could cite each other more precisely; the
  module that runs the probe could hold the probe's composition rules so a later change there routes to them.

Nothing in the executor's report was made untrue by the landing.

#### Checks

Checks run now, on the plan's rebased stack before the landing's fixes:

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets`, clean apart from one warning already on
  main; `cargo build -p farhelm --bins`; the library and binary unit tests of every crate the plan changes, through
  `python3 scripts/record-test-run.py` (`cargo nextest run --lib --bins` with `-p` for `farhelm-gui`, `farhelm-helm`,
  `farhelm-helm-client`, `farhelm-proto`, `farhelm-supervisor` and `farhelm`, 69c27550: 9134 passed, 19 ignored by
  design); the twenty end-to-end modules the plan edits, among them `structured_launches`, `codex_identity`,
  `host_creates`, `direct_agents`, `host_restarts` and `restart_with_resume` (b612b354: 307 passed; one test,
  `the_protocol_survives_a_login_zsh`, skipped itself at runtime because the worker has no zsh, and the plan does not
  touch it).
- Locally: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the changed files;
  `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0 unexplained);
  `python3 scripts/check-agents-md.py`; `python3 -B scripts/test-gui-agent.py`, since the plan changes the launch
  programs the desktop harness reads; and a full update of the desktop app's screenshot goldens
  (`python3 scripts/check-gui-goldens.py --update` through the recorder, c123d196). Only the Codex settings page
  changed, in light and dark; both pictures were looked at and published.

Checks run now, after the fixes: `python3 -B scripts/spec-for check` (0 errors), `dprint check` on the edited spec
files, and a comparison of the Codex settings pictures against the republished references (ff65849c: they match).

Reused: nothing from before this round. The fixes after the runs above changed only spec text, a module's routing
manifest and two screenshot reference ids, none of which any compiled test reads.

Skipped: the full test battery, because the runs above cover every crate and end-to-end area the plan changes; the
opt-in real-agent drift tests, which spend vendor turns (clippy compiles them).
