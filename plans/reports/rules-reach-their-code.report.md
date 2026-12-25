## What this was about

Nothing changed in the app. This plan is about the lookup that agents use before they change Farhelm's code: they ask
which written rules apply to a file, and read those. Fourteen findings in the review queue showed that the lookup left
rules out, or that a rule pointed to the wrong place. Someone changing how Farhelm connects to a running terminal, for
example, was not shown the rules about deleting and restarting sessions. The risk is that such a change breaks a promise
to users that its author never saw. On 2026-12-24 you decided to correct wrong or contradictory rules, in the rules
only, which covers thirteen of them. The fourteenth, on the launcher's list, came under your decision to fix what gives
a wrong result. All fourteen are done.

- **Missing entries.** Each part of the code lists the promises it keeps and the other parts it uses, and the lookup
  follows those lists. I added what was missing for the session list, for the parts of the supervisor that start, stop
  and reconnect to sessions and pass them credentials, for the launcher, and for the ten-minute limit on dictated
  recordings. One list had the opposite fault: the one for the dialogs in which Farhelm asks you something claimed every
  rule about terminal tabs, though only two concern it.
- **Rules in a file that the lookup doesn't show.** Earlier splits had moved rules into the files of smaller parts,
  although the larger part around them follows those rules too. Twelve rules are back in the shared files of the session
  launcher and of Settings, and six in the one for the supervisor's core. Two more moved to files that the core's lookup
  includes. The texts of these rules are unchanged.
- **Wrong references.** Five references to the rule about ending a terminal's processes named the file it was in before
  a split.
- **One rule that didn't say what it allows.** If a session is deleted while it restarts, Farhelm has to clean up what
  the restart started. For an agent that Farhelm integrates directly, without a terminal, it cleans up less. The rule
  (R-9A5TQ) said so only in passing and referred to another rule for the reason, which gives none. It now says so
  itself. If the session were deleted during the restart and the new agent failed to start, that agent could keep
  running with nothing recorded to clean it up later. If the new agent did start, the previous run's host process would
  be left running, and a failure to end the new one would not be reported. This is accepted because Delete waits until a
  restart is finished, and a failed create can only remove a session that was never restarted, so no known path leads
  there. The app's behavior is unchanged. I checked this against every place in the current code that deletes a session.

## Things you should know

- **Some entries go beyond the findings.** While checking the same lists the reviewers and I found a few more gaps of
  the same kind, and I closed them: the rule about Stop for the terminal connection, two rules about Delete for the code
  that starts sessions, one missing link between two parts of the supervisor, and the second rule for the dialogs. I
  also moved the rule on when a restart checks a Codex or Grok conversation, which one finding had named but the plan
  had not listed.
- **One rule went elsewhere than planned.** The rule on conversation reports (the message in which an agent tells
  Farhelm which conversation it is in) that arrive before a session is ready had been moved by another change in the
  meantime. I put it where both parts that follow it are shown it.
- **Some of the work was already done.** Other changes had added several of the missing entries (the one for templates,
  for example) and corrected a sixth wrong reference before this plan ran. I left those as they were.

## Open questions and possible follow-ups

Nothing here blocks approval. The first is already in the review queue, recorded at your request on 2026-12-24. The
others are not in the queue or in TODO.md.

- **A few launcher rules still don't reach the file that draws the launcher.** That file also has a part in at least
  four rules that stay with the launcher's smaller parts (R-RJ347, R-SSYB3, R-N11WK, R-GCKJP). The plan decided this:
  moving every rule that the file touches would undo the split. The finding in the queue
  (`launcher-rules-not-shown-for-view`) suggests splitting the file instead, or stating what it must keep in the search
  part's public rules.
- **Three rules on how a conversation report is accepted or rejected are not shown to someone changing the checks for a
  single agent** (R-BT97N, R-3ZMF0, R-E88T9). No finding named them. Unlike the gaps I closed, adding an entry would not
  help: the lookup shows only another part's public rules, so the three would have to move out of the part that mainly
  follows them.
- **Someone changing the database code is not shown three rules** on how Farhelm stores which agent process a session's
  conversation reports may come from (R-9KS5Z, R-DAA2M, R-ARM0G). That was so before this plan. The finding asked only
  that the supervisor's core be shown them, so I left it.
- **The launcher's shared file is nearly full.** It has about 600 bytes left of its 20 KB limit. The next plan that adds
  a rule there has to shorten something or record an exception. Shortening rules was outside this plan.
- **Wrong references could be found automatically.** A reference names a rule and its file, and nothing checks that the
  rule is in that file. The five corrected here would have been caught by such a check. The plan excluded changes to the
  lookup tool, so I didn't add it.

## The PRs

- [#6691](https://github.com/scode/farhelm/pull/6691/changes): the supervisor's and the session list's entries.
- [#6692](https://github.com/scode/farhelm/pull/6692/changes): the entries for the launcher, the checks of each agent's
  conversation reports and the dictation limit, and the narrower list for the dialogs.
- [#6693](https://github.com/scode/farhelm/pull/6693/changes): the shared rules on conversation reports.
- [#6694](https://github.com/scode/farhelm/pull/6694/changes): the launcher's and Settings' rules.
- [#6695](https://github.com/scode/farhelm/pull/6695/changes): the references, and the rule about a session deleted
  while it restarts.

## Checks run, reused and skipped

- `scripts/spec-for check --warnings`, after every PR: 0 errors and no new warning. 368 warnings remain, against 374
  before.
- `scripts/spec-for` on each file that a finding names: the missing rules are now listed.
- `scripts/check-agents-md.py`: passed.
- Reused: none.
- Skipped: all builds and tests, because only rule files, their history and the review queue's records changed. The
  review of user-facing texts, because no text in the app changed.

## The review gate's outcome

- **Code review**: each PR was reviewed by a separate Opus agent at high effort. None found anything above medium
  severity, and everything that needed a fix is fixed. The code reviewers did not look again after those fixes, but the
  spec-compliance reviews below ran on the fixed text.
- **Spec-compliance review**: each PR was reviewed on its own, and then the whole stack. On single PRs the reviews asked
  for a few more entries and more exact introductions, which I fixed. For #6691, a second, narrower review checked the
  fixes, and its own one finding is fixed too. The whole stack was then reviewed clean by four reviewers, apart from the
  missing PR numbers in the record of settled findings, which I filled in and checked locally. Nothing needed your
  decision.
