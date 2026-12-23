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
