### Since the last review

This plan was delivered twice before. Its second landing blocked on one question, and your answer is now built into the
PRs. No PR was added or dropped, and the stack was not rebased: it sits on the base the landing monitor pushed.

- **The question.** A Guarded Codex session could lose Guarded's settings for later conversations (`/new`, `/clear`)
  even when Codex was not running in a container. That happened when an agent wrapper, or a `codex` script earlier on
  `PATH`, pointed Codex at another folder and also did not answer Farhelm's question about where that folder is. Farhelm
  then fell back to the login shell's folder, wrote the profile where Codex never read it, and left only a warning in
  the session's hook log.
- **Your answer: hard failure.** When Farhelm cannot ask Codex where its configuration folder is, the session does not
  start. It shows Error, with a message that says Farhelm could not ask Codex where its configuration folder is, why
  (for example, it could not be started, it did not answer within the time limit, or it exited without naming a usable
  folder), that the session was not started without its settings, and what to check: that the wrapper or `codex` script
  passes `codex app-server --listen stdio://` through to Codex, and for a custom command, that the login shell's `PATH`
  finds a `codex` that answers. Nothing is written, so there is nothing to clean up. Launches that need no profile still
  skip the question. The fallback, its hook-log warning, and that warning's docs are gone. (Sessions started from
  intermediate development builds of this change may behave differently; no release produced them, so no user is
  affected.) The specs now say that when Codex cannot be asked, the launch fails, and they no longer list that as a case
  where Guarded's settings lapse.
- **What changed in each PR.** #5402 (the supervisor) carries the new failure, its error text, the specs and the design
  history, and the end-to-end tests that now need a stand-in `codex` that answers. #5406 changed only its release note
  draft. #5411 changed its end-to-end tests for the failure and the Codex, agent-wrapper and custom-command docs.
- **I raised the time limit from 10 to 30 seconds (a review finding, not part of your answer).** Before, a Codex that
  did not answer in time made Farhelm fall back to the login shell's folder; now it stops the launch. A wrapper that
  starts a container or fetches Codex before running it can take longer than ten seconds, and every one of its launches
  would fail. Codex itself answers in about a second, so the longer limit only changes how long a launch whose question
  will never be answered waits before showing its error. The docs and release note say 30 seconds.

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
  `codex app-server --listen stdio://` and asks it. When that fails, the session does not start (see above).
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
- **Older sessions otherwise keep working, with one narrowing.** Sessions started before this release keep their saved
  command, `-c` words included, through a plain Restart or Replace, but those launches now ask Codex for its folder too,
  so they also fail visibly when it cannot be asked. Clone and "Replace with…" compose the new command. On a host that
  asks before YOLO launches, an agent's request to clone or spawn from any Codex session started before this release is
  refused, because those saved commands no longer match what Farhelm composes now. Using "Replace with…" on the session
  once composes the new command, after which agents can copy it again. The release note draft says so; the docs page on
  approving agent requests does not (see the follow-ups).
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

Run in this round (test runs through `scripts/record-test-run.py`, identified by run id). The test runs and clippy ran
on the top of the stack; `cargo check` also ran at the two lower PRs' heads. After the test runs, only Markdown spec and
docs text changed (including the launch module's rule declaration, which sits in its spec file's header).
`dprint check`, `scripts/spec-for check` and the docs website build ran again after those changes.

- `cargo check -p farhelm-supervisor -p farhelm-helm -p farhelm-proto -p farhelm --all-targets` at #5402's and #5406's
  heads, so each PR builds on its own: clean.
- `cargo nextest run -p farhelm-supervisor --lib` over the launch shim and the agent kinds: run b1e36192, 253 passed, no
  runtime `SKIPPED`. This covers the profile write, the question and its refusal, the error text with and without the
  advice sentence, and cleanup.
- `cargo nextest run -p farhelm --test e2e` over the structured-launch, Codex identity, hook identity, prompting a
  running agent, host creation and containerized-session tests: run 62be939d, 100 passed, no runtime `SKIPPED`. This
  covers a real launch's profile, a wrapper that moves `CODEX_HOME`, a Codex that cannot be asked failing with the
  error, Guarded's profile, and Restart and Delete cleanup.
- `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings -A dead_code`: clean. Without
  `-A dead_code` it stops on one unused function in the helm's notification settings, which is already on main and which
  this plan does not touch.
- `cargo fmt`, `releasing/check-changelog.py format`, `dprint check` on the changed Markdown files,
  `scripts/check-test-sleeps.py` (321 test delays, none without a stated reason), and `scripts/spec-for check` (no
  errors): all clean.
- The docs website build: 41 pages built.

Reused: the protocol, desktop and helm suites the landing monitor ran on this stack before its block (its block lists
recorder runs `18c11ce0`, `16251ed3`, `fe334c94`, `71917d18` and `b282fd08` for clippy and the supervisor, protocol,
desktop, end-to-end launch and helm suites). The helm, protocol and desktop code is unchanged since then, in every PR;
this round changed the supervisor, its tests, the end-to-end tests, specs, docs and the release note.

Skipped: the full workspace battery (the targeted runs cover every changed area); the real-agent drift tests and a live
Guarded `/new` turn (they spend vendor turns and are opt-in).

### Review gate

Code review: reviewed, then corrected locally. A fresh Opus 5.5 review at high effort covered this round's changes. It
found that the first two PRs did not build on their own (a test helper sat in the last PR; moved). Its other findings
were fixed; the fixes were not re-reviewed by it, and are covered by the supervisor and end-to-end runs under Checks and
by the spec reviews below:

- the 30-second limit above;
- the error's wording for a question that got no answer;
- two end-to-end checks that could not fail, since a failed launch's cleanup removes a written profile anyway (the unit
  test shows that nothing is written);
- design notes that wrongly described sessions from development builds as surviving an upgrade;
- missing tests for the error without its Codex advice;
- an end-to-end test that did not check its question reached the stand-in `codex`;
- a duplicated sentence in the release note and inconsistent dates in comments.

One finding was declined: folding a small test helper into its callers. The helper supplies the stand-in `codex` those
tests need now that a launch fails when Codex cannot be asked, and its comment says so. The custom-command finding is
the first point under "Things you should know".

Spec-compliance review: reviewed, then verified via delta review. A full review of the whole stack (four reviewers, one
per group of rules) found nothing that needs you, and four rule texts to fix:

- the rule on which launches run through `bash -c` did not mention the question;
- the rules on when a session shows Error rather than Exited did not cover a Codex launch whose question goes
  unanswered;
- two rules claimed a non-UTF-8 `CODEX_HOME` refuses the launch, which holds only without the question;
- the Codex rule's "oldest verified version" did not cover the question.

It also flagged that one spec file had grown past its size budget. All were fixed. Because the fix touched the rules on
creating sessions, a fresh delta review of just those changes ran, with the result below.

That delta review (two reviewers) found one more summary line to align (a missing wrapper behind a Codex launch now
shows Error, not Exited) and asked the supervisor's launch module to declare the two wrapper-prefix rules it now carries
out, so later changes to it are checked against them. Both were made, plus a docs line naming the Codex version the
folder question was checked on. The module declaration changes which rules a review routes, so one more delta review
covered it, and came back clean.

Recorded only, for your information: the design history's entry for your answer sits above the last entry dated the day
before, so the file is not in strict date order.
