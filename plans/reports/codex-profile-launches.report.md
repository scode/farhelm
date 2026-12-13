### Since the blocked question

The plan blocked once, with three questions. All three PRs changed to apply your answers; none was added or dropped.

- The supervisor PR (#5402) now asks Codex where its configuration folder is before writing the profile (your answer to
  the wrapper question), and falls back to the login shell's folder with a warning when Codex cannot be asked.
- The launcher PR (#5406) now also writes Guarded's approval, sandbox and automatic-review settings into the profile
  (your answer to the `--approve-for-me` question).
- The tests and docs PR (#5411) was rewritten for both, and the changelog fragment carries your highlighted Breaking
  entry, including the saved Custom `-p`/`--profile` failure you accepted (its first paragraph is lightly reworded; your
  approved wording is quoted word for word in its notes for the release curator).

### What this was about

Codex has deprecated its `-c` command-line overrides, and Farhelm used `-c` for every Codex session it started or
resumed: for Guarded sessions' approval settings, the reasoning effort and workspace trust chosen in the launcher, the
conversation hooks that let Farhelm follow and resume conversations, and a recipe's or host's custom API endpoint. You
decided Farhelm should stop using `-c` entirely. After this plan, a Codex launch carries no `-c` at all:

- Guarded sessions start with Codex's own `--approve-for-me`.
- Everything else goes into a temporary profile file Farhelm writes for each launch into Codex's configuration folder
  (`$CODEX_HOME`, normally `~/.codex`), named `farhelm-<session>-<generation>.config.toml` and passed with `--profile`.
  The user's own `config.toml` is never opened. The file is removed when the launch fails, on Restart and on Delete. A
  launch with nothing to override writes no file and passes no `--profile`.
- Guarded's settings are also in that profile, so a conversation started later in the session (`/new`, `/clear`) stays
  Guarded too.
- New launches refuse `-p` and `--profile` in Codex Custom permission flags, since Codex refuses a second profile.
- To find the folder Codex really reads, Farhelm runs the session's own wrapper and `codex` once more as
  `codex app-server --listen stdio://` and asks it. When that fails, Farhelm uses the login shell's `CODEX_HOME` (or
  `~/.codex`) and logs a warning.
- The wire protocol goes to version 106, so a supervisor from before this change is refused rather than silently
  launching Codex without effort, trust or Guarded's settings for later conversations.

### Things you should know

- **The fallback warning goes to the session's hook log, not its terminal.** Your answer said to log a warning when
  Codex cannot be asked. The first version printed it into the session's terminal, but the rules for agent integration
  keep Farhelm's own lines out of the agent's terminal except for a short approved list (R-EM332), and this case is not
  on it. So the warning is one `profile-home` line, naming the folder used, in the session's hook log in Farhelm's state
  directory, the same log where hook failures are reported. The docs point users there. If you would rather see it in
  the terminal, that is a one-line change plus widening that rule, which needs your word.
- **The probe has costs, as expected when you chose it.** Each launch that needs a profile runs the wrapper prefix and
  `codex` twice, and Codex creates its own state files in the folder it is asked about. On Codex 0.177.4 the probe
  answers in under a second, but it is not offline: Codex runs a `git ls-remote` against GitHub on every start,
  including this one. That is Codex's own request, the same one a session start makes, not a new connection of
  Farhelm's. The probe gives up after about ten seconds and falls back.
- **For custom command launches, the folder probe runs plain `codex`.** Farhelm never reads the text of a command
  launch, so for those it probes whatever `codex` the login shell's `PATH` finds. A command that sets `CODEX_HOME` in
  its own text, or runs a differently named program, is not followed, and that session runs without the profile's
  settings with no sign. A machine with no `codex` on `PATH` gets the fallback and a hook-log warning on every such
  launch. Not probing command launches at all is the alternative; it would leave every command launch with the login
  shell's folder.
- **A wrapper that runs Codex in a container or sandbox with its own `~/.codex` does not work with the profile.**
  Farhelm writes the file on the host, at the path Codex reports, so such a session either fails to start (the path is
  not writable on the host) or runs without the profile. Before this change the `-c` flags reached a Codex inside a
  container, so some such setups that worked now fail at start; I judged that part of the mechanism you chose rather
  than a new question. The Codex and agent-wrapper docs and the Codex rules say so. The changelog fragment's caveat
  covers only the failed start (it "fails to start when Codex's configuration folder cannot be written"); it does not
  name container or sandbox wrappers, or a session that runs without the profile's settings.
- **A trusted project's own Codex settings can override the profile**, Guarded's settings for later conversations
  included; you accepted that caveat at planning. `--approve-for-me` still holds for the conversation a launch opens.
  That later conversations keep Guarded's settings was not checked with a live Codex `/new` turn (it spends vendor
  turns). Codex 0.177.4 was checked to load the three Guarded settings together with `--approve-for-me`, and Codex
  0.172.0 is the oldest version checked to read the profile at all.
- **A saved Custom `-p` or `--profile` now fails at Restart, as you accepted.** A Codex session saved before this
  release whose Custom permission flags include `-p` or `--profile` fails to start at its next Restart or plain Replace
  whenever Farhelm passes its own profile, which it does by default (hooks are on, and Guarded also uses it). Codex
  refuses a second `--profile`, prints that error in the session's terminal and exits. The user fixes it once with
  "Replace with…", taking the flag out. The changelog fragment carries your highlighted Breaking entry saying so.
- **Older sessions otherwise keep working, with one narrowing.** Sessions started before this release keep their saved
  command, `-c` words included, through a plain Restart or Replace; Clone and "Replace with…" compose the new command.
  On a host that asks before YOLO launches, an agent can no longer clone or spawn from any Codex session started before
  this release, because those saved commands no longer match what Farhelm composes now (R-6HYAQ). The fragment says so.
- **Leftover profile files.** A supervisor crash can leave a profile file behind in Codex's folder; nothing sweeps them,
  as you decided. Profile files of sessions that were never deleted also stay after a remote host is uninstalled or
  removed, one per session at most.
- **A Custom `-p` saved in a launch template is refused when the template launches, not when it is saved.** The existing
  template rules allow that split.
- **Codex's workspace trust is no longer visible in a session's saved command.** It used to show there only as a raw
  `-c {codex:trusted-cwd}` word; no rule promises that the session row shows trust, and Claude's trust never showed
  there either. A follow-up below would show trust properly for every agent that has it.
- **Two unrelated failures exist on the base and are untouched by this plan:** the workspace-wide
  `cargo clippy --all-targets -- -D warnings` fails on an unused helm function (`save_ntfy_config`), and `dprint check`
  flags `TRIAGE_OUTCOMES_ARCHIVE.md` as unformatted.

### Open questions and possible follow-ups

- **The end-to-end suite can reach a real installed `codex`.** A few existing e2e tests start hooked Codex command
  launches (four in `codex_identity`, and `hook_identity::hooks_can_be_disabled_by_kind`). The probe now runs plain
  `codex` for those, so on a machine with Codex installed the suite runs the real `codex app-server` against the test's
  private folder, which includes Codex's GitHub request. The tests still pass. A fixture login home that puts a stand-in
  `codex` on the path, as the new tests do, would keep them local.
- **Drift tests and `CODEX_HOME` from shell startup files.** The real-agent drift tests give Codex a private folder
  through the launch environment, so a `CODEX_HOME` exported by the user's shell startup files wins and the drift run
  writes its profile into the real folder. The drift docs now say so. Also passing the private folder as a wrapper
  prefix would close it, but that changes the drift runner and can only be checked with vendor turns.
- Show workspace trust on the session's summary card for every agent that has it, now that Codex's no longer shows up in
  the saved command.
- A live check that a `/new` conversation in a Guarded Codex session keeps Guarded's settings (one session, a few vendor
  turns).
- If you prefer, stop probing custom command launches (see "Things you should know").
- If you would rather see the fallback warning in the session's terminal than in its hook log, that is a one-line change
  plus widening the rule on Farhelm's own terminal lines (R-EM332).
- Give Delete's removal of profile files a time limit, or move it out from under the session's lock, in case
  `CODEX_HOME` is on a slow filesystem (see the review gate).
- A test pinning that a saved template with Custom `-p` is refused at launch, not at save.
- Name container and sandbox wrappers in the release note's caveat, if you want users told before they update.
- Spec tooling: when an end-to-end test cites a Codex rule, `scripts/spec-for` warns that the test module claims a
  product area it does not own, which is noise on every change touching those tests. The tool could treat a test's
  citations as a reason to show it those rules rather than as a claim.

### The PRs

- #5402 `feat!: carry codex launch settings in a per-session profile`: the supervisor's profile, the folder probe and
  fallback, cleanup on failed launch, Restart and Delete, and the specs for both.
- #5406 `feat: launch codex without the deprecated -c flag`: the launcher stops compiling `-c`, Guarded moves to
  `--approve-for-me` plus profile settings, Custom `-p`/`--profile` is refused, protocol 106.
- #5411 `docs: describe codex's per-session profile`: end-to-end and drift tests, the Codex, wrapper, hook and sandbox
  docs, and the TODO entry's removal.

### Checks

Run now, on the code as delivered (test runs through `scripts/record-test-run.py`, identified by run id):

- `cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e` selecting the launch shim's unit tests
  (`launch::tests::`), the structured-launch end-to-end tests (`structured_launches::`) and the Codex endpoint test in
  `host_creates`: run b61e04fc, 131 passed, no runtime `SKIPPED`. This covers the profile write, the probe and its
  fallback warning in the hook log, a wrapper that moves `CODEX_HOME`, Guarded's profile, Restart and Delete cleanup,
  and that the user's `config.toml` is untouched.
- `cargo fmt --all -- --check`, the test-sleep check (no unexplained delay),
  `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings -A dead_code` (clean; without
  `-A dead_code` it fails only on the pre-existing unused helm function named above), `scripts/spec-for check` (no
  errors), `dprint check` on the changed files, the docs website build, and `releasing/check-changelog.py format`; all
  passed.

Reused, all made during this round; each line says what changed after it and why its coverage still holds:

- The supervisor's probe, profile and cleanup unit tests, run b116a937 (283 passed), and the end-to-end Codex create,
  relaunch and fixture tests, run b0b7800f (53 passed). The only supervisor code changed after them is the fallback
  warning's destination, which run b61e04fc covers.
- The supervisor's agent-kind tests, run 0e42755f (140 passed); the helm's plain-Replace tests of stored launches, run
  f4825d9c (2 passed); the protocol version pin, run 56fd774c (1 passed). Only spec text in the launcher PR changed
  after them.
- The desktop app's screenshot goldens, run f281fa3d (passed, no differences): no picture changed with the Guarded
  wording, and the GUI code has not changed since.

Skipped: the full workspace test battery (the targeted runs cover every changed area, and nothing else depends on the
changed code); the real-agent drift tests and a live Guarded `/new` turn (both spend vendor turns and are opt-in).

### Review gate

Code review: corrected locally, not reviewed clean at this revision. Each PR had its own fresh Opus 5.5 review at high
effort, and one more such pass covered the code that changed after those reviews (where the fallback warning goes, and
the tests and docs that follow from it). The findings that mattered were fixed, among them:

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

Spec-compliance review: reviewed, then corrected locally. It is not "reviewed clean at this revision".

- The supervisor and launcher PRs each had their own review, and the supervisor PR had a second one after its fixes.
- In this round the whole stack was reviewed twice. The second review, of the stack as it stood after every earlier fix,
  asked for two kinds of text fix and found nothing that needs you:
  - the Codex, agent-integration and Restart rules now name a wrapper that runs Codex in a container or sandbox with its
    own `~/.codex`;
  - a launcher rule wrongly named Pi among agents with a per-launch trust override. Those text fixes, and the vacuous
    end-to-end check the code review also found, were corrected and verified locally, with no new routing or rule
    warnings, so no third review of the stack ran.
- One comment fix, in the code that ends a session's programs and removes its files on Delete, fell under the rules of
  the module that cleans up sessions. That module's rules got their own review against the whole stack, which came back
  clean.

Recorded only, for your information:

- Delete removes a session's profile files while holding the session's lock, with no time limit, in Codex's folder
  rather than Farhelm's state directory. That matters only if `CODEX_HOME` sits on a slow or hung filesystem.
- When the supervisor starts, it ends leftover agent programs of sessions it no longer knows. To decide which sessions
  it knows, it counts every file Farhelm saved for a launch, though a code comment says it counts only some of them.
  Codex's profile records now count too. The only effect is that a session missing from the database but still holding
  saved launch files is treated as known, so nothing of it is ended; nothing is lost. The mismatch predates this plan.
