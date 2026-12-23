## What this was about

When an agent asks Farhelm to start a session in a new Tensorlake sandbox, you get an approval card, and Allow on it is
the only confirmation. The card said that the sandbox bills while it runs. It didn't say how big the sandbox is, or that
Farhelm may first pay for a temporary sandbox to prepare a snapshot. Allow covered both without the card saying so.

At triage and on the planning page you decided that the card should show both, and that one new kind of card should
cover sandboxes and containers, so that a window that can't show the new facts can't approve either.

The card for a new sandbox now has two more rows. For a sandbox with 2 CPUs, they read:

> **Machine size:** 2 CPUs · 4 GB memory · 20 GB disk
>
> **Preparation:** If Farhelm needs to prepare a snapshot, Tensorlake bills for a temporary sandbox using 2 CPUs, 4 GB
> memory and up to 20 GB disk. Farhelm won't build a missing snapshot.

Preparing makes an already built snapshot ready for sessions. Building one installs the recipe's software, and an
agent's request never starts that. The card for a new container reads as before.

## Things you should know

- The card and the launch use the same record of what Allow covers. If the recipe's size changes while the card waits,
  Allow is refused rather than creating a sandbox of a different size.
- Only the two labels are new wording. The text beside them is what the launcher already says when you create a sandbox
  yourself.
- This plan was blocked once, because the required wording review couldn't run on that executor's machine. The landing
  monitor ran the review where it could, and the wording hasn't changed since.
- The plan expected no release note. I kept the changelog entry the first executor wrote, because the card changes for
  users.
- I rebased the PR onto main as it was when I took the plan over. The only conflicts were in the review bookkeeping and
  the decision history. Main had meanwhile restored the rule that launch cards show the full start and resume commands
  (#5974), and this card already does.
- Main has since gained #6000, which lets screen readers speak the approval card's rows in Farhelm's own words. The
  app's tests won't compile with both changes until this PR is adjusted. The first point below says what the landing has
  to do.

## Open questions and possible follow-ups

- Screen readers won't speak the two new rows, even once this PR is combined with #6000, unless the landing adds them.
  That change landed after I started, and it covers the card's other rows in Farhelm's own words but not these two,
  which are stored differently. Without the fix, someone using a screen reader could press Allow without hearing the
  size or the possible charge. I left this because #6000 isn't in the main this PR is built on, and an executor doesn't
  rebase again before delivery. The landing needs to do three things, then rerun the approval card tests:
  - In the card's drawing code, give `Fact::Composed` rows the same spoken label #6000 gives `Fact::Words` rows: the
    row's label, a colon, then its text exactly as shown.
  - In #6000's test helper `own_words`, count `Fact::Composed` rows as Farhelm's own words. The helper won't compile
    until it handles them.
  - In #6000's test `every_row_in_farhelms_own_words_is_read_with_its_label`, build the sandbox card with this PR's
    `scope` field, including a machine size, in place of `recipe` and `place`.

  Main's list of approval text that is still silent (R-R42A3) exempts rows in Farhelm's "fixed words". These two rows
  contain numbers, so the landing can change that to "own words".
- Two user docs pages, on approving agent requests and on Tensorlake sandboxes, don't mention the size or the possible
  preparation on this card. I left them because code PRs may not edit user docs pages. The next docs refresh should pick
  them up.
- One rule says that an older window keeps showing its last list of requests when it can't read a card (R-J058T, about
  template cards). The first executor found that such a window loses its connection to the helm instead. I left the rule
  because it was already inaccurate before this work. No user should meet the case, because the app only talks to the
  helm built into it.

## The PRs

- [#5993](https://github.com/scode/farhelm/pull/5993/changes): show the sandbox size and possible snapshot preparation
  on agents' approval cards, under a new kind of card, with the rules, tests and changelog entry.

## Checks

Run on the rebased PR:

- `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib`, limited to the approval card tests
  and the helm's environment launch tests: 117 of 117 passed (recorder run 857845be-05f1-4905-99ec-d87887b3dba0). An
  earlier attempt was cut off while still compiling and says nothing either way (2279710d-ea41-428e-b30b-319161633d18).
- `cargo clippy --locked -p farhelm-proto -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings`,
  `cargo fmt --check`, `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/todo-picker.py check` and `dprint check` on the changed
  Markdown files it covers, except the triage archive, which main already keeps unformatted: all passed.

Reused from before the rebase, because the PR's code is unchanged and nothing the rebase brought in touches it. None of
the runs here include #6000:

- The wider helm run of 167 tests, all passed (recorder run a1152758-cf0c-4832-abbe-7d7a8ebef18a).
- Three runs with part of the change undone, each of which failed as it should: the old card kind (recorder run
  dc91d895-706f-494f-ab14-264cd53070e3), the two rows removed (10c438ae-5a68-435b-95a3-8fe2ac059ca5), and the size and
  billing left out of the card's record (a45af1bc-12c7-44a3-b949-34e919d67c93).

Skipped: the supervisor, installer and provisioning suites, because none of their code changed. No real sandbox was
created, because the change is in what the card shows, not in how a sandbox is made.

## Review gate

- Code review by an Opus agent at high effort: no behavior bug. It made two minor wording points. One was fixed. The
  other added a changelog caveat about older windows, which was taken out again because no user can meet that case.
- Spec-compliance review: the first executor's review led to one fix, a neutral label for the preparation row. After the
  rebase I had the whole PR reviewed again. It asked for one source citation in the decision history, which I corrected
  locally.
- User-facing text review: the landing monitor ran it on Gemini 4 Neon at high effort, over all of #5993 at commit
  `687e7f05`, before the rebase. The result was clean.

### Landing

#### What else landed

This plan was one of seven that landed together, in this order: remote localhost links on the Mac
(`non-strict-loopback-mac-refusal`, #6009), permission requests after lost agent output (`acp-gap-stale-tool-actions`,
#6002), ended sessions whose agent process Farhelm refused for good (`exited-unusable-direct-agent-unknown`, #6008),
sandbox size on approval cards (`agent-launch-env-card-size-prepare`, #5993), warnings about old agent settings
(`clear-withheld-credentials`, #6003), three small gaps around hosts and launches (`helm-hosts-and-launch-gaps`, #5995,
#6005 and #6006), and choices and processes lost with an agent's background process (`direct-agent-host-loss`, #6001,
#6004 and #6010).

The change that lets screen readers speak the approval card's rows (#6000) reached main after this plan was built. The
executor's report says what had to be done to combine the two, and the landing did it. A screen reader now reads the
"Machine size" and "Preparation" rows with their labels, like the card's other rows, and #6000's test covers both. So
the first of the report's open points is settled, and so is its warning that the app's tests won't compile. No other
change on main or in this round touches these cards.

#### The landing's review

Two reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. Both found the
same thing to fix. The rules list the approval text that is still silent for screen readers, and by its wording the two
new rows were still on that list. I corrected the wording. The words the app shows are the ones the wording review read,
so it wasn't repeated. Three more reviewers checked how the seven plans and the recent changes on main work together:
one for the desktop app, one for the helm, and one for the supervisor and the protocol. They found nothing to fix here.

The rest of the report still stands, except that its test runs were made before the two changes were combined. The
suites under Checks ran on the rebased code. The executor's runs with parts of the change deliberately broken were not
repeated.

#### Leftover

Both are open points in the executor's report.

- **The user docs pages on approving agent requests and on Tensorlake sandboxes don't mention the size or the possible
  preparation.** I left it because code changes may not edit those pages. The next docs refresh should pick it up.
- **One rule (R-J058T) says that an older window keeps showing its last list of requests when it can't read a card, but
  such a window loses its connection instead.** I left it for the executor's reason: it was already inaccurate, and the
  app only talks to the helm built into it, so nobody should meet the case.

#### Checks

Checks run now, on Linux, on the round's seven plans together. The code that landed is the same as in commit 62b530b1.
The commits on main have other IDs, and main also gained two small changes meanwhile, to the agents' records tool and to
planning documents, which do not touch this code. Part of the checks ran just before the landing's own fixes, on commit
4bc0c3a6. After that commit only one fix changed code, the one for a refused process after a failed Delete. It is in the
supervisor alone, and the supervisor's checks were run again with it. The other fixes changed comments and the wording
of rules.

On the version that landed:

- The supervisor library suite, `cargo nextest run --locked -p farhelm-supervisor --lib`, on a boat sandbox: 2209
  passed, and the 12 others are ignored by design (run 275b660b-6e70-4450-92a2-8341ac1ad429).
- The new test for that fix, run once with the fix taken out, on a boat sandbox: it fails as it should, because the
  session shows as ended again (run 419b34e1-d746-4ae9-b55d-0189bca9647b).
- `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` passed, on a boat sandbox.
- End-to-end tests with real helm and supervisor processes, on a boat sandbox:
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(MODULES)::/)'` with the modules `direct_agents`,
  `session_lifecycle`, `agent_relay`, `host_connection`, `host_restarts`, `structured_launches`, `restart_with_resume`
  and `merged_hosts`: 181 passed (run 5ee15e6d-8fb7-487a-ad3a-c23aca4c575e). One of them printed `SKIPPED`: the sandbox
  has no zsh, so the connection to a remote host whose login shell is zsh was not checked.
- `cargo fmt --all --check` and `python3 -B scripts/spec-for check` passed.

Just before the landing's fixes:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 5008 passed in all (runs ecd32f7d-f47d-4847-9e57-d02107f4eb88 and 416d6dd9-a42b-47ce-9fbb-2d1c46abc87a).
  The 4 other tests in the suite are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2349 passed, and the 2
  others are ignored by design (run dcfe23fa-5454-418d-a8f4-cc5f630a4bf1).
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2600 passed, and the 13 others are ignored by design (run 4e2df822-29eb-42b3-9d6c-a86323fa18ce).
- The tests of the terminal model and of the command that starts a session from another one,
  `cargo nextest run --locked -p farhelm-grid-model -p farhelm --lib --test links --test model --test paths --test fixtures --test spawn_cli`,
  on a boat sandbox: 156 passed (run 5b9f07d0-bfe3-4339-bd99-939cbdc7a994).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture: all match
  (run 17da28bc-7ed9-4fed-ad6f-291e9dbfdac9).
- `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only an older entry in the archive of triage
decisions. That file's older records are not edited, so it was left alone.

Reused: no executor run is counted here as a pass of the landed code. The executors' runs with parts of a change
deliberately broken were not repeated. They show that the new tests notice the problems, on the code before the rebase.

Skipped:

- The other end-to-end tests, the smoke test that drives the real app, and the installer and provisioning tests. The
  library suites and the end-to-end tests above cover the code this round changes.
- A Mac. The landing has none, so the change to remote localhost links ran only in its unit tests.
- Live agents, which cost paid turns.
- On-demand CI. Landing does not require it.
