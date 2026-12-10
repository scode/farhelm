### What this was about

When Farhelm stopped storing and delivering subscription logins (#5218, #5221), two of the new product rules came out
less precise than they should be. The rule that Farhelm never ships vendor OAuth credentials onto hosts (R-RCF9H) said
"vendor OAuth" without saying which vendors, so read on its own it could be taken to forbid the GitHub token Farhelm
delivers, which is itself an OAuth token (`gh auth token`). Its enforcement line also said review only, although two
existing tests already pin it. The upgrade rule (R-VRQS8) promised that connected hosts clear the old Claude Code
subscription token on their next connection, without saying that a failed credential lookup on the helm keeps the host's
launch credentials as they were, and so leaves the old token in place until a later delivery succeeds.

During planning you approved new wording for both rules, word for word. This plan applied it and changed nothing else.
R-RCF9H now says "agent vendor OAuth", and it cites the test that the old login credential kinds are no longer accepted
and the test that Claude's launch credentials carry only the API endpoint values. R-VRQS8 now says the clearing is
deferred past a failed credential lookup (citing R-JGYNP, the rule that keeps a host's last delivered credentials when a
lookup fails), speaks of a Codex auth.json "already on the host" instead of "previously delivered", and cites the
lookup-failure test. The opening paragraph of the product spec's credentials part restates R-RCF9H and now says "agent
vendor OAuth" too. A dated history entry records your approval, and the TODO entry is gone. No code, no behavior and no
docs page changed.

### Things you should know

- The deferral is narrower in practice than the new R-VRQS8 sentence suggests. Saving a new value for a credential that
  a connected environment host uses (its Codex endpoint token, say) pushes to that host straight away, and once the helm
  can look up both Claude's and Codex's credentials, that push also rewrites the launch credentials and drops the old
  Claude token. So the token can go before the next connection, not only at it. The wording you approved is still true.
  It describes the ordinary case, and the cited R-JGYNP makes clear which lookups are meant.
- The text is exactly what you approved. Only the line breaks differ, because the repository's formatter rewraps
  paragraphs at 120 columns.
- This plan does not touch the queued review item about upgrades that can leave the Claude subscription token on a host
  (a delivery that reached the host without Farhelm recording it, and an old settings file whose cleanup keeps failing).
  Both of those routes are still open, and the item stays queued for triage.

### Open questions and possible follow-ups

- R-RCF9H's one-line summary says Farhelm does not "store or ship" these credentials, while its detail says it does not
  "accept, store, or deliver" them. You approved the summary as worded, so it stays. The mismatch predates this plan and
  is already in the review queue, as the item noting that this rule's summary and detail list different verbs.
- "Until the next successful connection" in R-VRQS8 could be read as "a connection that succeeds" rather than "a
  connection whose credential lookup succeeds". The surrounding sentence makes the meaning clear, so nothing was
  changed. A later rewording could say "next successful delivery".
- The spec routing tool did not route the Claude Code and Codex parts, although both restate R-RCF9H in their opening
  paragraphs; the review found them by searching. Both already speak of agent logins, so they stay consistent. A
  possible tooling improvement is to have the routing also list parts whose text cites a rule the change edits.

### PRs

- #5230 — docs: clarify the no-vendor-OAuth rule and the login cleanup's deferral

### Checks run, reused and skipped

- Run: `dprint check` on the four changed files (the two spec parts, the spec history and TODO.md), which passed.
- Run: `python3 -B scripts/spec-for check`, which reported 0 errors and 380 warnings (381 before). The warning removed
  was the checker's flag on the word "previously" in R-VRQS8, which the new "already on the host" wording replaces. No
  warning names R-RCF9H or R-VRQS8.
- Checked: the three tests the new citations name were confirmed to exist under those names. They were not executed,
  because no code changed.
- Skipped: all Rust, JavaScript, desktop, installer and provisioning tests. This is a spec-text and TODO change only,
  which the repository's validation rules exclude from runtime tests.

### Review gate's outcome

- The independent general review (Opus 5.5, high effort) found one low-severity problem. The commit message said the old
  token is cleared "only" at the next connection, which ignores the credential-save push described above. The message
  was reworded. The reviewer confirmed that the approved texts match, that the cited tests exist and pin what the
  coverage notes claim, and that the history entry and TODO removal are right.
- The spec-compliance review was clean. Every approved text is reproduced word for word, there is no rule edit beyond
  the approved ones, the intro paragraph and the history entry are in place, and the docs pages stay true. Its
  record-only notes are the three items under "Open questions and possible follow-ups" above. The stack is one PR, main
  did not move, and its content did not change after that review (only the commit message was reworded), so the same
  review also stands as the whole-stack review before delivery.

### Landing

#### What landed with it

Nothing. Since the executor's rebase, main gained only plan bookkeeping, and this was the only plan in the round. The
landing made no fixes: the PR merged exactly as delivered, rebased onto the newer main.

An independent reviewer and I read the change against main and against the plans still being built. We checked that the
new text of both rules, and the reconciled opening paragraph of the product spec's credentials part, is word for word
what you approved at planning, with no other change to any rule. We checked that the five tests the two rules now cite
(the three new citations and the two upgrade tests R-VRQS8 already cited) exist under those names and pin what the
rules' coverage notes say. We also checked that the new sentence in R-VRQS8 is true of the helm today: when it cannot
look up an agent's credentials, it leaves the host's launch credentials as they were, old Claude token included.

The spec-compliance review was clean. It found nothing to fix and nothing that needs you. It repeated two points that
the executor's report already makes or that are already queued:

- R-VRQS8 says the old Claude token is removed at "the next successful connection" after a failed lookup. A later
  successful push of a replaced credential, while the host stays connected, removes it too, so it can go sooner. The
  wording you approved is still true of the ordinary case, and changing it would need you again.
- Two items in the review feedback queue touch these rules, and this plan addressed neither, as it did not claim to, so
  both stay queued. One, which the report names, describes two other ways an upgrade can leave the old Claude token on a
  host. The other asks how R-RCF9H fits a recipe whose custom base image already has a signed-in Claude Code or Codex,
  and an endpoint token field that accepts a pasted OAuth token.

#### For plans still being built

- `ssh-host-credentials` (PR #5226) rewraps the same opening paragraph of the credentials part. Its rebase will conflict
  there and must keep "agent vendor OAuth", or this plan's change to that paragraph is quietly undone. Its new history
  entry sits at the same place as this plan's, which only needs both entries kept. The narrower R-RCF9H helps that plan,
  since its delivery of GitHub tokens to SSH hosts can no longer be read as forbidden.
- `schema-107-combined-host-test` will meet a conflict in TODO.md, because its entry sat directly below the one this
  plan removed. Keeping both sides resolves it.

#### Checks

This plan changes only rule text in the product spec, its history file and TODO.md, so no runtime tests ran (the
repository's validation rules exclude them for a change like this). These checks ran locally on the PR as it landed.
Main after the merge is that exact tree plus plan bookkeeping.

- `python3 -B scripts/spec-for check`: 0 errors and 380 warnings. The executor saw 381 before its change, and the one
  that went is the checker's flag on the word "previously" in R-VRQS8.
- `dprint check` on the four changed files: passed.
- The five tests the two rules now cite were confirmed to exist under those names in those files. They were not run,
  because no code changed.

Reused: nothing; the executor's 381 warnings serve only as the earlier baseline. Skipped: every Rust, JavaScript,
desktop, installer and provisioning test, since nothing they exercise changed.
