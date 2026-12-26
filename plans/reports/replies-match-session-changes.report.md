# Session actions match the list they came from

## What this was about

The review queue held ten problems in which the list of sessions changed while an action, a question or a slow reply was
still open, and Farhelm then did the wrong thing or told you something untrue.

- **It opened or started the wrong thing.** After you deleted the open session, Farhelm could open another one that was
  being deleted too. When Replace asked whether to start a YOLO session, two of its three answers started whatever the
  session had become by then, not what the question had shown, and one of them also turned the host's question off.
- **It got stuck or forgot.** New group failed every time once one of its sessions was gone. Agents that started many
  sessions pushed your own recent setups out of New. A tunnel's port on your computer stayed open after its session was
  gone.
- **It said something untrue, or nothing.** Replace said that both sessions still existed when the original was gone. A
  Stop that took longer than 20 seconds and then could not close a tab told nobody. The quick switcher, Rename and the
  waiting line named a session's own sandbox by a generated name and not as the sidebar does.
- **Two smaller ones about Farhelm's log.** A host could add lines to it, or disguise them.

On 2026-12-24 you decided to fix all of them. All ten are fixed, with the limits below. The sandbox name is fixed in the
three places you decided on.

## Things you should know

- **Every answer to Replace's YOLO question now covers only what the question showed.** If the session or its host
  changed meanwhile, nothing is replaced and the session says so. "Start, and don't ask again on this host" saves the
  host's setting first. If the Replace is then refused or fails, the setting stays saved, and the session's message says
  so. If the window neither lists the session nor has it open by then, no message tells you that the setting was saved;
  you accepted that on 2026-12-25.
- **Replace keeps the group, pin and mute of an original that somebody else deletes meanwhile.** Farhelm clears all
  three when such a Delete ends, and the new session would have started without them. It now gets what the original had
  when you chose Replace. One case is not exact: if you unpin, unmute or ungroup the original while the new session
  starts, and the other Delete then ends before Farhelm copies the three, the new session still gets what you had just
  removed. I left that case, because both have to happen during one start and following it would take a good deal more
  machinery.
- **A slow Delete that fails in the end leaves its session passed over** when Farhelm picks the next session to open,
  until you delete it again and get an answer, or the app reconnects. The plan chose this, because such a session is
  only passed over: a click still opens it.
- **New group now goes on without sessions that are gone, but still fails while a filter is on or the list is cut
  short.** The dialog can't tell then whether a session is gone or only not shown, and a group quietly smaller than you
  asked for would be worse. The plan set this limit, since what you decided covers sessions that the list proves gone.
- **New group and Rename keep the keyboard focus when their session goes.** Save and Create now go inactive the way a
  busy button does, and the line that explains it is announced to screen readers. For Rename that goes a little beyond
  the plan, because the two dialogs share that code.
- **The Stop message changed.** When Stop times out, it now points to Notifications for tabs that could not be closed.
  The notice names the host, the session and the tabs. A Stop that _fails_ after the 20 seconds still says why only in
  Farhelm's log. I left it because two other reports in the review queue already cover it
  (`timed-out-action-line-never-settles`, `late-restart-launch-failure-only-logged`).
- **A sandbox or container with an alias shows its recipe's label** in the quick switcher, the waiting line and Rename,
  such as "dev sandbox", as it already does in the sidebar. Typing the alias, or the generated name of one without an
  alias, still finds the session.
- **A tunnel's port closes with the host's next complete session list**, so it can stay open for a moment after the
  session is gone. A host that is only disconnected keeps its tunnels.
- **Your recent setups now have their own limit of 100 launches per host.** Setups that were already forgotten do not
  come back.
- **Six rule changes were not in the plan, or not in these words.** All describe what the code does, and the rule
  reviews found none that needed you:
  - Replace carries over the group, pin and mute also when the original goes while the new session starts (R-GBQAC);
  - a host answers "no such session" to an ordinary Delete only when it has no such session, which Replace now relies on
    (R-YNYEV);
  - the helm tells the app that a Replace is still going on only when it really continues after its 20-second limit; you
    don't see this mark itself (R-JEEEJ);
  - your recent setups come from the agents and shells you start yourself. Commands, and sessions that agents start,
    neither count nor push one out (R-6AHDZ; the plan had this in less exact words);
  - the choice of the next session also leaves out sessions on a Tensorlake sandbox that you created in Hosts, when that
    is being deleted (R-6B2BH);
  - a change to the hosts never moves the quick switcher's selection off a session that is still listed (R-GKGJR).

## Open questions and possible follow-ups

None of these needs an answer now.

- **Three more places show a sandbox's generated name**: the card for an unavailable host, a waiting approval and the
  card that appears over a session's row. The question before a bulk action and Replace's YOLO question don't use the
  sidebar's label either. Left over because you have not decided on them, and an approval may need the exact name. They
  stay in the review queue (`environment-sessions-show-internal-resource-name`).
- **New group still clears the marks when the name is already in use**, so you have to mark the sessions again. Left
  over because your decision covered only sessions that are gone. It is now part of another queued finding about the
  same rule (`small-marked-actions-clear-the-marks`).

## The PRs

- [#6712](https://github.com/scode/farhelm/pull/6712/changes): text and session IDs from a host can't add or disguise
  lines in Farhelm's log.
- [#6713](https://github.com/scode/farhelm/pull/6713/changes): Replace succeeds when the original is already gone.
- [#6714](https://github.com/scode/farhelm/pull/6714/changes): Notifications says which tabs a late Stop could not
  close.
- [#6715](https://github.com/scode/farhelm/pull/6715/changes): a session's tunnels close once its host no longer has it.
- [#6716](https://github.com/scode/farhelm/pull/6716/changes): agents and commands no longer push out your recent
  setups.
- [#6717](https://github.com/scode/farhelm/pull/6717/changes): every answer to Replace's YOLO question starts what it
  showed.
- [#6718](https://github.com/scode/farhelm/pull/6718/changes): Farhelm opens no session that is being deleted by itself.
- [#6719](https://github.com/scode/farhelm/pull/6719/changes): New group goes on without sessions that are gone.
- [#6720](https://github.com/scode/farhelm/pull/6720/changes): the quick switcher, the waiting line and Rename use the
  sidebar's name for a sandbox or container.

## Checks run, reused and skipped

Run now, on the build sandbox unless it says otherwise. "The top" is the state of the last PR.

- All tests of the desktop app, the helm and the shared protocol crate:
  `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto`. Run before the last wording fixes: 9016
  passed, 22 skipped (run cd67febf-faeb-44d2-933b-5d881f8d792d, last PR at 1a728ad0ad88). After them, all tests of the
  app again: 5947 passed, 19 skipped (run 330492e9-6d51-404e-ba23-2ffdd2c20235, last PR at 22120d72ac72). Since then one
  comment was rewrapped.
- Clippy with warnings as errors, all targets, for the same three crates:
  `cargo clippy --locked … --all-targets -- -D warnings`, passed on the same code, and again for the app after the
  wording fixes.
- Each of #6712 to #6719 compiles by itself, tests included:
  `cargo check --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --all-targets`, passed. After that, only one
  sentence that the app shows was reworded in #6717 and one in #6719, with their tests. The third reworded text is in
  #6720, which the runs above cover.
- Source checks at the top, on this machine: `cargo fmt --check`, dprint, the changelog fragments, the instruction and
  rule checkers and the test sleep check, all without errors.

Reused from earlier in this plan:

- End to end with a real helm, host and command line (tunnels, merged hosts, agents listing and starting sessions,
  GitHub checkouts, agent launches): 60 passed, none skipped itself (run 1a94f445-56e0-4141-9fe4-03ffc106b5cd, last PR
  at eb1a2d634fae). Since then only what Replace copies from the original and the app's three texts changed. None of
  these tests use either, and the other tests cover both.
- The host's own tests around Delete, Restart and requests: 103 passed (run ee423995-a38e-4f1f-a25f-a951ee4de3ff). This
  plan changed only comments, one test's name and one test's message in that crate, and nothing there since.
- Clippy for the host's crate and for the command line, the other clients, the fixtures and the terminal hosts: passed
  at eb1a2d634fae or just before it. Nothing in those crates changed since.
- Pictures of the quick switcher, Rename, New group, Replace's YOLO question, notices, sessions and approvals: unchanged
  against the stored ones, on this machine (run 215d075d-d8e4-49f6-8b7b-0311da3ca94a, at 36e78a48c333). Since then the
  app has changed only in comments, tests and the three texts of the wording review below, and no picture shows those
  texts.

Earlier runs of this plan failed in eight tests. All were new tests of this plan, or existing ones that relied on what
it changes. Each was corrected and passed later.

Skipped:

- The other picture scenes, the browser and installer tests, and the macOS app: nothing they show or cover changed.
- Tests with real agents: they are opt-in, and nothing about how an agent runs changed.
- The full end-to-end and host suites: this plan changes no code that the host runs, and the parts of the end-to-end
  suite that meet the changed code ran.

## The review gate's outcome

- **Code review.** A fresh reviewer read each PR, and again the later change to what Replace carries over. The findings
  were fixed, except where the plan had already decided otherwise or the gain was too small for the machinery. The one
  of those that you could notice is the inexact case of Replace's group, pin and mute above.
- **Rule review.** Each PR that changes a rule was reviewed, and then the whole stack by four fresh reviewers. Two of
  them objected to one thing: Replace could lose the original's group, pin and mute, which was only written down as a
  known gap. It is now fixed, and three fresh reviewers checked that change. They found one sentence of a rule too
  strict, which was then corrected without another review, since nothing in the behavior changed. Outcome: reviewed,
  verified by a review of the changes, then corrected locally. No finding needed your decision.
- **In-app wording.** One review of all texts that the stack adds or changes, by Gemini 4 Neon at high effort. It had
  three findings, and all three were fixed: the waiting line says "Replacing in dev sandbox…" and no longer "on"; a
  Replace whose YOLO question went out of date says that nothing was replaced; and New group, with none of its sessions
  left, says "These sessions are no longer available. You can copy the name or cancel." The tests of these texts were
  updated and pass.
