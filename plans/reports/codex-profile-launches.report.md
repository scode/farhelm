### Since the last review

This plan was delivered once before. Its landing blocked once, the rework that followed blocked once more, and both
answers are now in the PRs. No PR was added or dropped, and no product code changed since that delivery. #5402 gained
two design-history entries, the Codex rule's citation of your confirmation, and one end-to-end test fix. #5406 gained
the release note's container caveat and a note for the release curator. #5411 changed only through the rebase. In
detail:

- **The landing review's question.** Two kinds of Codex launch still run without Farhelm's profile. The only sign is
  Farhelm's existing notice that a Codex session reported no conversation about a minute after its first prompt, and
  nothing warns about the lost effort, trust or endpoint settings, or, for a Guarded session behind a container wrapper,
  Guarded's settings in later conversations. The two kinds are a wrapper that runs Codex in a container or sandbox with
  its own Codex folder, and a custom command that sets `CODEX_HOME` inline or runs a program not named `codex`. The
  landing monitor answered on your behalf: accept and document both gaps, with no code change. The supervisor PR (#5402)
  records that answer in the design history, with the alternatives it weighed. The launcher PR (#5406) puts both cases
  in the release note's caveats: a container or sandbox wrapper used to get Farhelm's settings on the command line and
  no longer does, unless the same Codex folder is visible at the same path on the host and inside the container. A note
  for the release curator covers a session whose saved Custom permission flags carry `-p` or `--profile` and is reused
  elsewhere: "Replace with…", the desktop's Clone and a template compose the launch again, so they refuse the flag with
  Farhelm's own message, while an agent's clone or inherited spawn reuses the saved command, which then fails at start
  the way Restart does. This follows from how those paths launch (see "Older sessions otherwise keep working"); a search
  of the tests found none that reuses a session with a saved `-p`, so it is unverified, and the fragment marks it for
  the curator to check before it goes into the release entry.
- **Your own confirmation of the Guarded part.** The next spec review of the whole stack found that one part of that
  answer was not the landing monitor's to give, because it weakens an approval and sandbox guarantee: a Guarded session
  behind such a container wrapper stays Guarded only for the conversation its launch opens, and later conversations
  (`/new`, `/clear`) follow the container's own Codex settings while Farhelm still shows the session as Guarded. The
  plan blocked on that, and you accepted it. The supervisor PR now records your confirmation in the design history next
  to the landing monitor's answer, and the Codex rule on the per-session profile cites it where it lists the cases the
  profile does not reach.
- **One end-to-end test fixed (#5402).** While gathering evidence for this report, a Codex test failed. It checks that a
  Codex started inside a session cannot take over the conversation Farhelm tracks for the session, including a report
  made while the session is still starting
  (`codex_identity::nested_native_codex_reports_cannot_replace_the_foreground_conversation`). It failed once in a group
  run and in 2 of 5 single-test runs on this stack, and passed 5 of 5 on main. It waited for the session's hook log file
  to appear as its sign that the hook had reported, and this plan's fallback warning can now create that file first.
  This was a timing problem in the test only; Farhelm's behavior is unchanged. The test now waits for the hook's own
  line. It then passed 13 of 13 runs, and a fresh review of the fix found no correctness problems; its three comment and
  style points were fixed.
- **Rebased twice.** The stack now sits on current main. What main gained in between (fixes to clearing and restarting
  sessions, spec tooling, plan bookkeeping) does not touch Codex launches. Main is still at wire protocol 105, so this
  plan's 106 stands. The textual conflicts were resolved by keeping both sides: in #5402, a supervisor module's spec
  front matter and the design history; in #5406, the design history; in #5411, the folder-trust sentence on the Codex
  docs page, which now keeps main's list of hosts beside this plan's sentence about the profile. #5411 changed only
  through that rebase.

Before that delivery, the plan blocked once during building, with three questions, and the PRs apply your answers.
Farhelm asks Codex where its configuration folder is before writing the profile. Guarded's settings also go into the
profile. A saved Custom `-p`/`--profile` failing at Restart is accepted, with a highlighted Breaking release note.

### What this was about

Codex has deprecated its `-c` command-line overrides. Farhelm used `-c` for every Codex session it started or resumed:
for Guarded sessions' approval settings, for the reasoning effort and workspace trust chosen in the launcher, for the
conversation hooks that let Farhelm follow and resume conversations, and for a recipe's or host's custom API endpoint.
You decided Farhelm should stop using `-c` entirely. After this plan, Farhelm composes no Codex launch with `-c`;
sessions saved before this release keep their old command until it is composed again (see "Older sessions otherwise keep
working"):

- Guarded sessions start with Codex's own `--approve-for-me`.
- Everything else goes into a temporary profile file that Farhelm writes for each launch into Codex's configuration
  folder (`$CODEX_HOME`, normally `~/.codex`). The file is named `farhelm-<session>-<generation>.config.toml` and passed
  with `--profile`. The user's own `config.toml` is never opened. The file is removed when the launch fails, on Restart
  and on Delete. A launch with nothing to override writes no file and passes no `--profile`.
- Guarded's settings are also in that profile, so a conversation started later in the session (`/new`, `/clear`) stays
  Guarded too.
- New launches refuse `-p` and `--profile` in Codex Custom permission flags, since Codex refuses a second profile.
- To find the folder Codex really reads, Farhelm runs the session's own wrapper and `codex` one extra time as
  `codex app-server --listen stdio://` and asks it. When that fails, Farhelm uses the login shell's `CODEX_HOME` (or
  `~/.codex`) and logs a warning.
- The wire protocol goes to version 106. A supervisor from before this change is refused, rather than silently launching
  Codex without effort, trust or Guarded's settings for later conversations.

### Things you should know

- **The fallback warning goes to the session's hook log, not its terminal.** Your answer said to log a warning when
  Codex cannot be asked. The first version printed it into the session's terminal. But the rules for agent integration
  keep Farhelm's own lines out of the agent's terminal except for a short approved list (R-EM332), and this case is not
  on that list. So the warning is one `profile-home` line in the session's hook log, which is in Farhelm's state
  directory. The line names the folder used, and the same log is where hook failures are reported. The docs point users
  there. Showing it in the terminal instead would be a one-line change plus widening that rule, which needs your word.
- **The probe has costs.** Each launch that needs a profile runs the wrapper prefix and `codex` twice, and Codex creates
  its own state files in the folder it is asked about. On Codex 0.177.4 the probe answers in under a second. Your answer
  assumed the probe is offline. It is not: Codex runs a `git ls-remote` against GitHub every time it starts, so each
  launch that needs a profile now makes that request twice, once for the probe and once for the session. The request is
  Codex's own, not a new kind of connection of Farhelm's. The probe gives up after about ten seconds and falls back. The
  probe's code comments explain why it exists, as you required, and say that it is not offline.
- **For custom command launches, the folder probe runs plain `codex`.** Farhelm never reads the text of a command
  launch, so for those it probes whatever `codex` the login shell's `PATH` finds. A command that sets `CODEX_HOME` in
  its own text, or runs a differently named program, is not followed. That session runs without the profile's settings,
  and the only sign is the existing notice that the session reported no conversation. The landing monitor accepted this
  gap on your behalf. A machine with no `codex` on `PATH` gets the fallback and a hook-log warning on every such launch.
  The alternative is not to probe command launches at all. That would save the extra `codex` run and its GitHub request
  on every hooked command launch, the fallback warning on machines without `codex`, and the end-to-end suite reaching an
  installed `codex` (below). The cost is that a command launch would always use the login shell's folder, so a `codex`
  wrapper script on `PATH` that moves the folder would lose the profile there. I recommend keeping the probe, since the
  usual command is plain `codex` and the probe is exact for it.
- **A wrapper that runs Codex in a container or sandbox with its own Codex folder does not work with the profile.**
  Farhelm writes the file on the host, at the path Codex reports. So such a session either fails to start (the path is
  not writable on the host) or runs without the profile, with no sign beyond that same notice. That includes, for a
  Guarded session, Guarded's settings in later conversations. The conversation the launch opens stays Guarded through
  `--approve-for-me`. Before this change the `-c` flags reached a Codex inside a container, so this is a regression for
  those users. The only way back is to make the same folder visible at the same path on the host and inside the
  container. The landing monitor accepted this gap on your behalf, and you confirmed its Guarded part yourself. The
  release note's caveats, the Codex and agent-wrapper docs, and the Codex rules all say so.
- **A Guarded session can also lose Guarded's settings for later conversations without a container.** When a wrapper
  points Codex at another folder but Farhelm cannot ask Codex where that is (the probe times out, or the wrapper does
  not pass `app-server` through), the profile goes to the login shell's folder and Codex never reads it. The
  conversation the launch opens stays Guarded through `--approve-for-me`, and the session's hook log gets the fallback
  warning. The last spec review judged this covered by your own answer, because you chose the fallback and Guarded's
  settings in the profile together, and unlike the container case a warning is written. A stricter reading would treat
  it like the container case, so you may want to confirm it (see the open questions). It is narrow: it needs a wrapper
  that moves the folder and a probe that fails.
- **A trusted project's own Codex settings can override the profile**, Guarded's settings for later conversations
  included. You accepted that caveat at planning. `--approve-for-me` still holds for the conversation a launch opens. No
  live Codex `/new` turn checked that later conversations keep Guarded's settings, because that spends vendor turns.
  Codex 0.177.4 was checked to load the three Guarded settings together with `--approve-for-me`. Codex 0.172.0 is the
  oldest version checked to read the profile at all.
- **A saved Custom `-p` or `--profile` now fails at Restart, as you accepted.** This affects a Codex session saved
  before this release whose Custom permission flags include `-p` or `--profile`. It fails to start at its next Restart
  or plain Replace whenever Farhelm passes its own profile, which it does by default (hooks are on, and Guarded also
  uses it). Codex refuses a second `--profile`, prints that error in the session's terminal and exits. The user fixes it
  once with "Replace with…", taking the flag out. The changelog fragment carries your highlighted Breaking entry saying
  so.
- **Older sessions otherwise keep working, with one narrowing.** Sessions started before this release keep their saved
  command, `-c` words included, through a plain Restart or Replace. Clone and "Replace with…" compose the new command.
  The narrowing is on a host that asks before YOLO launches: there, an agent can no longer clone or spawn from any Codex
  session started before this release, because those saved commands no longer match what Farhelm composes now (R-6HYAQ).
  The fragment says so. Once a Codex release drops `-c`, such an old session fails at Restart until the user uses
  "Replace with…"; nothing migrates these sessions automatically, and the release note does not mention that case.
- **Leftover profile files.** A supervisor crash can leave a profile file behind in Codex's folder. As you decided,
  nothing sweeps them. Profile files of sessions that were never deleted also stay after a remote host is uninstalled or
  removed, at most one per session.
- **A Custom `-p` saved in a launch template is refused when the template launches, not when it is saved.** The existing
  template rules allow that split.
- **Codex's workspace trust is no longer visible in a session's saved command.** It used to show there only as a raw
  `-c {codex:trusted-cwd}` word. No rule promises that the session row shows trust, and Claude's trust never showed
  there either. A follow-up below would show trust properly for every agent that has it.
- **Two failures on main are not caused by this plan and are left as they are.** The workspace-wide
  `cargo clippy --all-targets -- -D warnings` fails on an unused helm function (`save_ntfy_config`).
  `scripts/spec-for check` reports one error: another plan's delivered report (host provisioning and credentials) cites
  a rule that only that plan's own PRs add. It clears when that plan lands.

### Open questions and possible follow-ups

- **The end-to-end suite can reach a real installed `codex`.** A few existing e2e tests start hooked Codex command
  launches: four in `codex_identity`, and `hook_identity::hooks_can_be_disabled_by_kind`. The probe now runs plain
  `codex` for those. So on a machine with Codex installed, the suite runs the real `codex app-server` against the test's
  private folder, and that includes Codex's GitHub request. They pass at the delivered revision (run 6c1f0e34). A
  fixture login home that puts a stand-in `codex` on the path, as the new tests do, would keep them local.
- **Drift tests and `CODEX_HOME` from shell startup files.** The real-agent drift tests give Codex a private folder
  through the launch environment. A `CODEX_HOME` exported by the user's shell startup files wins over that, so the drift
  run writes its profile into the real folder. The drift docs now say so. Also passing the private folder as a wrapper
  prefix would close the gap, but that changes the drift runner, and only vendor turns can check it.
- Show workspace trust on the session's summary card for every agent that has it, now that Codex's no longer appears in
  the saved command.
- Confirm, or ask for a change to, the Guarded fallback case without a container (see "Things you should know"): a
  Guarded session whose wrapper moves the Codex folder, when Farhelm cannot ask Codex where it is, keeps Guarded only
  for the conversation its launch opens. It was read as covered by your earlier answer; say if you want it handled
  differently.
- A live check that a `/new` conversation in a Guarded Codex session keeps Guarded's settings (one session, a few vendor
  turns).
- If you prefer, stop probing custom command launches (see "Things you should know" for what that saves and costs).
- If you would rather see the fallback warning in the session's terminal than in its hook log, that is a one-line change
  plus widening the rule on Farhelm's own terminal lines (R-EM332).
- Give Delete's removal of profile files a time limit, or move it out from under the session's lock, in case
  `CODEX_HOME` is on a slow filesystem (see the review gate).
- A test pinning that a saved template with Custom `-p` is refused at launch, not at save.
- Spec tooling: when an end-to-end test cites a Codex rule, `scripts/spec-for` warns that the test module claims a
  product area it does not own. That warning is noise on every change touching those tests. The tool could treat a
  test's citations as a reason to show it those rules rather than as a claim. Relatedly, a change to a test that a rule
  names as its enforcing test does not bring that rule into the review's reading list; the test fix in this round showed
  that gap.

### The PRs

- #5402 `feat!: carry codex launch settings in a per-session profile`: the supervisor's profile, the folder probe and
  fallback, cleanup on failed launch, Restart and Delete, the specs for both, and the design-history records of your
  decisions.
- #5406 `feat: launch codex without the deprecated -c flag`: the launcher stops compiling `-c`, Guarded moves to
  `--approve-for-me` plus profile settings, Custom `-p`/`--profile` is refused, protocol 106, and the release note
  draft.
- #5411 `docs: describe codex's per-session profile`: end-to-end and drift tests, the Codex, wrapper, hook and sandbox
  docs, and the removal of the TODO entry.

### Checks

Run in this round, on the new base (test runs through `scripts/record-test-run.py`, identified by run id). Main moved
underneath twice, so everything ran again. Most items below ran just before the one test fix, which changed only that
test's file, so their coverage still holds. The Codex identity e2e run, the `-p farhelm` clippy rerun, `cargo fmt` and
the sleep check also ran at the delivered revision, after the fix, because they read that file:

- `cargo check -p farhelm-supervisor -p farhelm-helm -p farhelm-proto -p farhelm -p farhelm-gui --all-targets`: clean
  apart from main's unused helm function named above.
- `cargo nextest run -p farhelm-supervisor --lib` over the launch shim, the agent kinds, launch records and the Codex
  tests: run f9a83a57, 282 passed, no runtime `SKIPPED`. This covers the profile write, the probe and its fallback,
  Guarded's profile settings, and cleanup.
- `cargo nextest run -p farhelm --test e2e` over the structured-launch tests and the Codex endpoint test: run 65d636f5,
  26 passed, no runtime `SKIPPED`. This covers a real launch's profile, a wrapper that moves `CODEX_HOME`, the fallback
  warning, Guarded's profile, Restart and Delete cleanup, and that the user's `config.toml` stays untouched.
- `cargo nextest run -p farhelm-helm --lib` over launch compilation, the YOLO guard and the Codex tests: run 1de98275,
  69 passed.
- `cargo nextest run -p farhelm-proto --lib` over launches and the protocol version pin: run aaf5ba8f, 89 passed.
- `cargo fmt --all -- --check` (before and after the fix), `releasing/check-changelog.py format`, and `dprint check` on
  the 35 changed Markdown files: all clean. `scripts/spec-for check`: the one error named above, from another plan's
  report; none from this plan.
- `cargo nextest run -p farhelm --test e2e` over the Codex identity tests and
  `hook_identity::hooks_can_be_disabled_by_kind`, at the delivered revision: run 6c1f0e34, 6 passed, no runtime
  `SKIPPED`. Before the fix, one of them failed (run 020f8f51, and 2 of 5 single-test repetition runs, 95ed896b and
  be7279e6) and passed 5 of 5 on the stack's base (235405fa, 4b62fe7d, 64826f2e, 54eeed25, 8d8bb074); after it, 13 of 13
  single-test runs passed (3e00463c, 146872a8, a5694418, 4f71f018, 770d2aa5, a3e64b98, cae14411, 0f65002b, ad5dabda,
  0715ff1d, then after the review's comment changes 6988936d, dab1a38d, 917ee07f).
- `cargo clippy --workspace --all-targets -- -D warnings -A dead_code`: clean, and again for `-p farhelm` at the
  delivered revision after the test fix. Without `-A dead_code` it fails only on main's unused helm function.
- `scripts/check-test-sleeps.py`, before and after the fix: 317 test delays inspected, none without a stated reason.
- `scripts/check-gui-goldens.py` (the desktop app's screenshot goldens): run 317396eb, all four jobs passed with no
  differences, so the Guarded wording changes match the goldens on the new base.
- `cd website && bun install --frozen-lockfile && bun run build` (the docs website): 41 pages built, all internal links
  valid.

Nothing is reused from before the last delivery: main gained desktop, supervisor and helm changes since then.

Skipped: the full workspace test battery (the targeted runs cover every changed area; other crates see only the new
protocol version and the changed launch types, which the all-targets compile of every crate that uses them and the
desktop goldens exercise); the real-agent drift tests and a live Guarded `/new` turn (both spend vendor turns and are
opt-in).

### Review gate

Code review: reviewed, then corrected locally. Each PR had its own fresh Opus 5.5 review at high effort, and one more
such pass covered the code that changed after those reviews (where the fallback warning goes, and the tests and docs
that follow from it). The findings that mattered were fixed, among them:

- the probe closed Codex's input too early and sometimes got no answer;
- test stand-ins for Codex did not answer the probe, which slowed each launch by ten seconds;
- a failed Restart removed the new profile before the old program was confirmed stopped.

The last pass found six problems, all fixed and verified locally without another review:

- one end-to-end check had become vacuous once the warning moved out of the terminal;
- the hook-log docs did not name the new `profile-home` line;
- a warning sentence could have lost the folder name to the length cap;
- three comment fixes.

Three findings were declined:

- probing command launches as plain `codex`, kept and described under "Things you should know";
- turning an internal six-value tuple into a struct, not needed for this change;
- a test helper that matches over harnesses with a catch-all, which the per-harness rule does not cover in test code.

After that delivery, the only code change is the one test fix. It had its own fresh Opus 5.5 review at high effort,
which found no correctness problems and three comment and style points, all fixed and verified locally. Everything else
was rebases, design-history text and the release note's caveats; the compile and test runs under "Checks" cover the
rebased code.

Spec-compliance review: reviewed, then corrected locally. It is not "reviewed clean at this revision".

- Before the first delivery, the supervisor and launcher PRs each had their own review, the supervisor PR a second one
  after its fixes, and the whole stack two more. Their text fixes were made; one comment in the session cleanup code got
  its own review of that module's rules, which came back clean.
- After the landing block, a full review of the whole stack (three reviewers, one per group of rules) found one thing
  that needs you, the Guarded part of the container-wrapper gap, and nothing else to fix. You accepted it. That review
  ran before the second rebase, whose changes from main do not touch Codex launches.
- The second rebase's conflict resolutions in spec files (a supervisor module's front matter and the design history)
  keep both sides' entries unchanged. No reviewer read them; I checked them locally with the spec checker, which reports
  no error or new warning from this plan.
- Your confirmation's edits (the design-history entry and the Codex rule's citation of it): verified via a delta review
  of just that change on the current base, which found no rule problem and suggested one optional change. That change
  was then made and corrected locally: your confirmation got its own entry instead of being appended to the landing
  monitor's, so the history does not read as if you had also confirmed the parts the landing monitor answered for you.
  The move changes no rule and had no further review.
- The test fix: verified via a delta review of just that change against the Codex rules the test enforces, which came
  back clean. The new wait implies the old one, every assertion is unchanged, and the test enforces those rules at least
  as strongly as before; no spec change was needed.

Recorded only, for your information:

- Delete removes a session's profile files while holding the session's lock, with no time limit, in Codex's folder
  rather than Farhelm's state directory. That matters only if `CODEX_HOME` sits on a slow or hung filesystem.
- When the supervisor starts, it ends leftover agent programs of sessions it no longer knows. To decide which sessions
  it knows, it counts every file Farhelm saved for a launch, though a code comment says it counts only some of them.
  Codex's profile records now count too. The only effect is that a session missing from the database but still holding
  saved launch files is treated as known, so nothing of it is ended; nothing is lost. The mismatch predates this plan.
- The landing monitor's design-history entry says both kinds of launch lose their settings "with no warning", and lists
  Guarded's settings among what either kind loses. Two details are looser than that: Farhelm's existing notice still
  fires when a Codex session reports no conversation about a minute after its first prompt, and a custom command launch
  is never Guarded. Your confirmation's entry right after it states the Guarded case exactly. The earlier entry is left
  as the landing monitor wrote it, as the record of its answer; no action is needed unless you want it reworded.
