### What this was about

The agent records tool is `cargo xtask records`. Executors and the landing monitor use it to keep their logs and notes
in the separate agent records repository, and its `backup` command mirrors that repository. Each executor checkout, and
the landing monitor's, is a "slot" with its own clone of the records repository. The trailing code review found six
problems in the tool, and on the 2026-12-12 triage you marked each `fix code`, with the condition that a fix turning out
complex would block instead. None did. When this plan was set up on 2026-12-13 you chose one reviewer per PR (Opus at
high effort, general charter) and no line-count gate. The six problems, with what each PR now does:

- **Old Git versions failed in confusing ways.** The tool relies on Git 2.32 to pass its settings through the
  environment and to keep your own Git configuration out, and `backup` relies on Git 2.41 (`git fetch --porcelain`). On
  an older Git, such as the 2.39 that ships with Debian 12 and with Apple's command line tools, those settings were
  silently ignored, and `backup` reported a usage error as "could not fetch from the records repo". The tool now checks
  the Git version first and refuses with a message naming the minimum: 2.32 for `path` and `push`, 2.41 for `backup`.
  The check runs before any token is read or minted and before any clone is made. The agent records guide states both
  minimums.
- **A password dialog could hang an executor.** Git never asked on the terminal, but on a Linux desktop session with
  `SSH_ASKPASS` set it could still open a graphical password dialog if the records host answered with an authentication
  challenge. The executor would then wait on a dialog nobody sees, while holding its clone's lock. The tool now switches
  off every way Git (and ssh, should a remote ever use it) could ask for a password. The test of the credential helper
  (the script that hands Git the records token in clones made by hand) does the same, so it cannot open a dialog when
  run on a desktop.
- **The backup could raise a false "rewritten history" alarm.** That alarm exists to flag a possible destructive force
  push to the records repository. It fired on any ref Git failed to update, including a local failure such as a stale
  lock file. It now fires only when the new commit really does not contain the old one; any other failed update is
  reported as a failed fetch.
- **A mistake in the records config file could print the records remote or the Cloudflare account id.** The tool
  promises never to quote either in an error, because those messages end up in logs and reports. A syntax error or a
  wrong value in the config file printed the offending line or value. Config errors now give only the line and column
  and what was expected, never the line's text or the value.
- **A symbolic link in place of a record's folder sent writes outside the clone.** Anyone with write access to the
  records repository could commit a link where a record's folder belongs. On every other slot, `path` would then print a
  folder outside the clone, the agent's log would be written there, and `push` would never carry it. Slot clones now
  check links out as plain files, and `path` and `push` refuse a record folder that is a link, or that any folder above
  it inside the clone is.
- **The test for record names that look like wildcards could not fail.** Notes may have names like `?.md` or `[a]*.md`,
  and the tool tells Git to read every name literally. The test meant to catch a regression there passed even with that
  setting removed. It now fails without it. A second test covers the check that decides whether a change on the remote
  that collides with a local edit was the slot's own earlier push.

### Things you should know

- **The Git minimums are split, not one floor.** The triage left the choice open. `path` and `push` need 2.32 and
  `backup` needs 2.41, so a Debian 12 host can still run an executor, and only its backup would be refused.
- **Password prompts: one setting beyond the triage's list.** The triage named Git's askpass settings. The reviewer
  pointed out that removing `SSH_ASKPASS` alone does not stop ssh from prompting, because ssh then falls back to its own
  default askpass program. The tool therefore also sets `SSH_ASKPASS_REQUIRE=never`, which tells ssh never to use one.
  The records remote is HTTPS today, so this only matters if it ever moves to ssh.
- **The backup's lock-failure test pins today's Git output.** The new test makes a stale lock file break a fetch and
  checks the exact line Git prints for it. A future Git that reports lock failures differently would fail that
  assertion, though the backup itself would still report a failed fetch rather than a rewritten history.
- **Unknown keys in the config are still named.** A typo such as `account_idd = ...` is reported as an unknown field
  named `account_idd`. Key names are not configured values, and the name is what lets you find the typo; the value is
  never printed.
- **Links inside a record are kept as they are on the remote.** Checking links out as plain files changed what the tool
  compares and stages when it brings a clone up to date: a link committed inside a record now stays a link in the
  records repository, instead of being committed again as a plain file by the next slot that touches it. The reviewer
  found that, before this was handled, such a link would never settle after an interrupted update; the PR fixes that and
  tests it.
- **The triage's description of the wildcard test's blind spot was wrong, and the fix had to differ.** The triage said
  giving the neighboring notes local edits would expose the problem. It does not: Git reads a name that exactly matches
  a file it already tracks as that file alone, even with wildcards on, so the test kept passing without literal names. A
  wildcard name only reaches its neighbors when the name is not tracked. The rewritten test therefore uses notes one
  slot created but never pushed, colliding with notes another slot added. With literal names switched off, the neighbors
  drop out of the clone's index and the test fails. Both the reviewer and I confirmed this against plain Git 2.43. The
  triage also asked to remove or correct the test's note named `:x.md`, which claimed to cover Git's special meaning of
  a leading `:`. That case was dropped: the `:` is special only at the start of a path, and every path the tool writes
  starts with `farhelm/`.

### Open questions and possible follow-ups

- The spec rule R-JZ3D1 (root internals spec) lets development tooling assume a single-user machine: it need not defend
  against hostile other accounts on the same machine, and within one run it may act on process numbers and file names it
  recorded. Its detail lists what counts as development tooling (test harnesses, capture and recording scripts, deflake,
  the docs preview), and that list names neither the records tool nor the plans tooling. This plan's list of rules to
  honor applied the rule to the records tool anyway. Nothing in this stack depends on the allowance: the fixes only
  tighten the tool. If nothing changes, the records and plans tooling are, on paper, not covered by the allowance they
  already behave under. I recommend adding both to the list in a later spec change. It widens what the rule covers,
  which is why it is yours to decide and this plan did not do it.
- The records tool's own contract file (`xtask/CONTRACT.md`) is empty. It could state the promises this plan made
  firmer: no records remote or account id in any error, never waiting for a password, the Git minimums, and plain record
  folders only. The tests added here would enforce them. This is optional.

### The PRs

- #5409: refuses a Git older than the tool needs, before any token or clone.
- #5410: stops Git and ssh from opening password dialogs.
- #5412: raises the rewritten-history alarm only for a real rewrite.
- #5413: keeps the records remote and account id out of config error messages.
- #5415: refuses record folders that are symbolic links.
- #5416: makes the wildcard-name tests fail when names stop being read literally.

### Checks

Run now, on the stack's final commit:

- The records tool's test suite through the test recorder
  (`cargo test --manifest-path xtask/Cargo.toml --target-dir target/xtask`, run `bc9c27eb-8f07-4edf-ab67-d83fba7ddfc6`):
  41 unit and 43 integration tests passed.
- `cargo fmt --manifest-path xtask/Cargo.toml -- --check` and
  `cargo clippy --manifest-path xtask/Cargo.toml --target-dir target/xtask --all-targets -- -D warnings`: clean.
- `python3 -B scripts/spec-for check`: 0 errors (238 warnings, all already on main).

Run while the PRs were built: the same test suite through the recorder after every change, all passing (run id prefixes
`9da3aed6`, `abdb9cd7`, `dc658e57`, `81a6d49f`, `776f8f08`, `8781159f`, `c6c9e26a`, `61196166`, `10617603`, `456d493a`,
`b0be1b97`, `00f0d093` and `34e6c3cd`; one run, `d575caf9`, failed on a test written in this session and fixed before
anything was pushed). The final-commit run above supersedes them. Each protection was also checked by breaking it on
purpose: the symbolic link tests fail with the folder check turned off, the link-settling test fails with its fix
reverted, and both wildcard tests fail with literal names switched off.

Reused: `python3 -B scripts/test-records-git-credential.py`, run on #5410 (passed); no later PR touched the credential
helper or its test. `python3 scripts/check-agents-md.py` (0 errors, 6 warnings already on main) and `dprint check` on
the changed Markdown files other than the triage outcomes archive (clean), run on the PRs that changed those files; no
later PR changed them again.

Skipped: the test-sleep checker, which reads Rust tests under `crates/` only, not the records tool's. Every other Rust,
JavaScript, desktop, installer and provisioning test, because nothing outside the records tool, its guide, the
validation inventory's line for it and the credential helper's test changed. `dprint check` on the triage outcomes
archive, whose older, frozen entries already differ from dprint's formatting. No changelog fragments: every PR is a
`chore` or `test` change to maintainer tooling with no effect for someone running Farhelm.

### Review gate

Each PR had its own reviewer (Opus at high effort, general charter). None found a blocking problem, and every finding
was addressed in the PR it concerned. The ones that changed behavior: the notice `backup` sends when it cannot start now
names the Git version as the cause; ssh's own askpass is switched off; a config value written with a leading `~` was
still quoted by one error path, now fixed, and type errors for numbers and booleans are covered; links inside a record
settle after an interrupted update. The rest were wording, test strength and documentation fixes.

The whole-stack spec-compliance review was clean: every finding was informational and needed no change. The stack edits
no spec file, and the four rules the plan had to honor hold. The records tool gained no defense against other accounts
on the same machine (R-JZ3D1), no machinery for overlapping runs (R-6HKFY), and no new lock or startup sweep (R-7NVTN).
It also gained no dependency or copied source (R-WT484). No product promise, shared contract or module rule covers the
changed behavior. The review revised one of the plan's planning-time answers: "does it add a credential flow or trust
decision?" is a qualified yes rather than no. Refusing linked record folders is a new trust decision, and switching off
password programs narrows a credential flow. Both only tighten maintainer tooling that no rule covers, so there is
nothing for you to approve. The review also noted that R-JZ3D1's list of development tooling leaves out the records and
plans tooling, which is the first follow-up above.

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was based, main gained an instruction change that leaves
rebasing onto main to the landing monitor instead of executors (#5414), a "Plan decisions to revisit" entry in TODO.md
about the template editor, and plan bookkeeping. None of it touches the records tool, so nothing interacted. The stack
rebased without conflicts, and all six PRs merged.

#### Fixes made at landing

Two of the triage outcome entries this plan moved to the archive (those for #5412 and #5415) had their Execution line
wrapped past dprint's width. The landing rewrapped both lines in the top PR, #5416, rather than in the PRs that added
them, because the next PR's appended entry sits right after each and would have conflicted. This only changes line
breaks. The report says the archive's `dprint check` was skipped because older entries already fail it; that held, but
it also hid these two lines, which the landing found by checking only the appended region.

#### Review

The spec-compliance reviewer found the stack compliant, with nothing to fix. The stack edits no spec file, and the
records tool has no rules of its own, so no product promise or module rule covers what it changes. The four rules the
plan had to honor hold, and each PR's triage bookkeeping moved exactly its own outcome. The new text in the records
guide and the validation inventory is true of the code. The reviewer agreed with the report's revised concern answer:
refusing linked record folders and switching off password programs only tighten maintainer tooling, so nothing needs
your approval.

#### Possible follow-ups

The report's two follow-ups stand: adding the records and plans tooling to R-JZ3D1's list of development tooling (your
call, since it widens the rule), and stating the records tool's promises in its own contract file. The reviewer also
noted that #5410 changed the credential helper's test without touching its line in the validation inventory; that line
only names what the test covers and is still accurate, so this needs no action.

#### Checks

The checks ran at the rebased tip (`e531612a`, a pre-merge commit) before the landing fix, which changes only two lines
of the triage outcomes archive. After the fix, `dprint check` and `spec-for check` ran again at the new tip (`ce3c9881`,
also pre-merge), and the merged commits differ from that tip only in `plans/`.

- The records tool's test suite (`cargo test --manifest-path xtask/Cargo.toml --target-dir target/xtask`, through the
  recorder): run `352eaaaf-65c5-4ec8-8556-3cc833970e2c`, 41 unit and 43 integration tests passed.
- `cargo fmt --manifest-path xtask/Cargo.toml -- --check` and
  `cargo clippy --manifest-path xtask/Cargo.toml --target-dir target/xtask --all-targets -- -D warnings`: clean.
- `python3 -B scripts/test-records-git-credential.py`: 8 tests passed.
- `python3 -B scripts/spec-for check`: 0 errors and 238 warnings, the same warning count as main has without this plan.
- `python3 scripts/check-agents-md.py`: 0 errors, with only the 6 warnings main already has.
- `python3 -B scripts/check-test-sleeps.py`: no unannotated delay. As the report says, it reads only Rust tests under
  `crates/`, so it says nothing about the records tool's tests.
- `dprint check` on the changed Markdown: clean, except that the triage outcomes archive still fails on older entries
  that were already unformatted on main. The entries this plan appended pass after the landing fix.

Skipped: every other Rust, JavaScript, desktop, installer and provisioning test, since nothing outside the records tool,
its credential helper's test, two instruction files and the review-queue bookkeeping changed. Hosted CI runs only on
demand and was not run.
