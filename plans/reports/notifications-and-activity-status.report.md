## What this was about

Seven review findings about the session list's unread dot and about blocked-agent alerts, each fixed as you decided in
triage on 2026-12-12 and in the planning answers of 2026-12-13, one PR each:

1. **Seen sessions turning unread.** A session you watched until its output stopped, marked read, or unmuted could light
   the unread dot again a minute or so later for output you had already seen. Hosts report a working session's latest
   activity in batches, up to a minute late, stamped with when it happened, and that stamp looked newer than the seen
   mark. The helm now stores its own clock time with every seen mark and counts a row unseen only when its activity is
   newer than both, and the app marks a running session seen again when you leave it. While the PR was being built it
   turned out that a mark taken while the session's host is unreachable (or just reconnected, before the helm has its
   new session list) cannot be dated honestly either way, so the plan blocked. The landing monitor answered for you and
   chose option B: such a mark records no new mark time, so after an outage a session you already looked at may show the
   unread dot again, but output nobody saw is never hidden. The rejected option A would have recorded the time anyway,
   which hides the unread dot for everything the host did before the mark, possibly hours of output nobody looked at.
   The monitor records answers like this in TODO.md's "Plan decisions to revisit". The rules and the release note
   describe option B for every kind of seen mark; the "Read the session list" docs page gives it as a caveat only on its
   sentence about a mute ending, as the decision asked, since that sentence promised "seen up to that moment".
2. **Two different length limits for an alert's reason.** An agent whose `farhelm agent notify` reason was far too long
   was told a notification may carry 2000 bytes; a slightly-too-long one was told 500 characters. Both refusals now give
   the 500-character limit; the 2000-byte early check on the host is unchanged.
3. **Notify from an impossible session id.** The helm accepted a blocked report whose session id it cannot represent,
   unlike every other agent command that acts on a session. It now refuses it. A working host never sends such an id, so
   nobody sees a difference.
4. **Which terminal clicks clear a blocked mark.** The rules said any click in the terminal clears an agent's blocked
   mark and counts as attention; in fact only clicks the terminal forwards to the running program (when the program has
   mouse reporting on) do. The rules now say so, in the wording you approved. A click while mouse reporting is off is an
   accepted gap, though it still counts as attention for the alert when the session is open and waiting in the active
   window, as it did before.
5. **A blocked report lost with its connection.** If the helm's connection to a host dropped while it was handling an
   agent's `farhelm agent notify`, the blocked alert could go unsent. The helm now finishes the report on its own once
   it has accepted it, whatever happens to the connection.
6. **Switching to a session before the app has caught up.** A switch sends the "user attended" signal only when the
   app's row already reads as waiting. Switching in the short time between the helm seeing a wait or a blocked mark and
   the app's row showing it sends nothing, so the alert is not withdrawn and the mark stays. As decided, this stays as
   it is and the rules now call it an accepted gap, in the wording you approved.
7. **When attention starts counting for an alert.** The rules said attention counts from when the agent began waiting;
   the helm can only count from when it first sees the wait in a session listing. So if you look at or type into a
   session in the few seconds between the agent starting to wait and the helm noticing, that does not count, and the
   alert can still be sent if the session keeps waiting. As decided, the rule now says that, with the gap stated, in the
   wording you approved; no code changed.

## Things you should know

- **Quitting the app while a running session is open does not mark it seen on the way out (PR 1).** That session can
  still turn unread from activity reported after you quit. The release note says so.
- **One unrelated spec bookkeeping fix rode along in PR 6.** The desktop session list's spec now records that it uses
  the helm's preferences, as its code already did. No behavior changed.
- **Docs.** Only the "Read the session list" page changed (PR 1, the mute-ending caveat). Its lines about switching to a
  session or clicking in its terminal stay true in ordinary use, so PRs 4, 6 and 7 left it unchanged.
- **The release-note fragment for PR 5 names only the lost alert.** The same fix also stops two problems of the blocked
  mark, which has not shipped yet: a session could be marked blocked without the session list showing it until something
  else changed, and an alert could stay queued for an older blocked mark that the per-host limit had just dropped. Those
  are kept as context for whoever curates the changelog, not as entries.

## Open questions and possible follow-ups

- **The quick switcher can stretch the switch gap of item 6 to several seconds.** A quick-switcher pick of a session the
  sidebar does not hold (filtered out, or past the list's cap) is judged by the switcher's own session list, which is
  read once when it opens and never updated. For such a pick the gap lasts from opening the switcher to the pick, not
  just the moment before the app's row catches up. The session list's own rule (R-B7W3Y) now says so, but the product
  rule you approved still calls the gap a "brief window" (R-8XZ82), and changing approved wording needs you. Options:
  name the quick-switcher case in the product rule, or leave it. Recommendation: name it in the next wording change; it
  is accurate and cheap, and nothing breaks meanwhile.
- **The attention-start wording of item 7 says "a remote agent".** Sessions on the helm's own machine are also seen
  through a listing, so they have the same short window. Options: drop "remote" from the approved wording, or leave it.
  Recommendation: drop it in the next wording change, for the same reason.
- **The reason-length rule leaves out the host's early check.** The rule on what the helm refuses as a blocked reason
  (R-7CNC8) says only "empty or over 500 characters", but the host also refuses anything over 2000 bytes before
  cleaning, so a reason padded with whitespace can be refused although it would clean down to 500 characters. This was
  already so before the plan; PR 2 kept the check and only fixed the message. Recommendation: state the 2000-byte early
  check in the rule, since the check exists to bound what the host relays and nobody needs a reason that long.
- **Changes to terminal click forwarding are not routed to the attention rules.** A change to how terminal clicks are
  forwarded to the running program (the desktop terminal and the input-mapping crate) does not currently bring up the
  notification and status-row rules for review, which is how item 4's wording went unnoticed. Recommendation: add that
  link in the spec manifests.
- **A pre-existing lint failure in the helm.** `cargo clippy --all-targets -- -D warnings` on the helm fails on an
  unused store method used only by tests (`HelmStore::save_ntfy_config`), in code this plan does not touch.
  Recommendation: a small cleanup PR.
- **Small wording leftovers, all optional.** Two comments on the new mark time mention "an older helm", which the
  version-matching rules rule out; three comments cite a host-internal rule where the host's public status rules would
  do; the helm store's spec still says "seen stamps" for what is now the seen record; the docs caveat on mute endings
  could also mention clock skew; the approved click wording (R-KAMR0) could be read as covering link clicks and
  Shift-drags, which are never forwarded.
- **Optional test for item 7.** No test pins that a waiting alert's attention start is the helm's first observation, or
  that a blocked alert's start is taken before the blocked mark is saved (so that a switch made as soon as the mark
  shows still withdraws the alert).

## PRs

- PR 1, seen sessions no longer turn unread from held-back activity: #5427
- PR 2, one length limit in both reason refusals: #5434
- PR 3, notify refuses an unrepresentable session id: #5435
- PR 4, only forwarded clicks clear a blocked mark (rules only): #5436
- PR 5, a blocked report survives its connection dropping: #5439
- PR 6, switch-before-row-update accepted as a gap (rules and a comment): #5441
- PR 7, alert attention counts from the helm's first sighting (rules only): #5442

## Checks

Run now, at the final revision: `cargo fmt --all -- --check`, `python3 -B scripts/spec-for check` (0 errors),
`python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py`, and `dprint check` on the
changed Markdown files: all pass. Clippy, in separate commands: `cargo clippy --all-targets -- -D warnings` on the
desktop app, the protocol crate and the host passes; the same on the helm fails only on the pre-existing unused helm
method above, which stops it at the helm library; and on the helm with `-A dead_code` added, all its targets pass. So
dead code is ruled out everywhere except the helm's test targets, which were linted with dead code allowed.

Reused, from the stack's tip just before the whole-stack review's fixes (those fixes changed only rule text and one
module manifest, so the code tested is the final code):

- Library tests of the helm, the desktop app and the protocol crate, plus the host's notify-refusal tests
  (`validate_agent_verb`), run fd0efae2: 6510 run, 6508 passed. The two failures were helm provisioning tests that
  install the workspace's built `farhelm` binary, which was stale from an older build (it spoke an older protocol
  version) because a library-only run does not rebuild it. After building it, both passed (run 35e76ded). The test
  runner keeps no output for passing tests, so the retained output cannot rule out a SKIPPED early return. Each took
  about a minute, where a skip returns at once, which suggests they ran their systemd and ssh setup.

Run per PR (recorder run ids):

- PR 1: broad helm, desktop and protocol run 6e7df3dd failed on tests this change had to update (a store test's
  positional insert, five desktop tests now seeing the new leave mark); after the fixes, the next broad run eeaf8e8f
  failed only on one more such desktop test, rerun on its own as f8186114 (pass). The final broad run 2226d177 failed
  only on the new leave-mark test, because the test's own fake helm answered out of order; the test was fixed to answer
  in order, and the fixed test passed alone (a6179e95) and again in the tip run fd0efae2. Route tests for seen and mute:
  4eb11f50. Mutation checks: 5b9c9c66 and 920b0cf4 (the new leave-mark test fails with its guard disabled, as intended).
- PR 2: `validate_agent_verb` tests 3ec4bf94, 9f99d2df.
- PR 3: notify tests c1e75b27; a246c2c7 with the new check disabled fails as intended.
- PR 5: notify tests c9f0a533; 04a395fe with the report run inline (the old shape) fails as intended.
- PRs 4, 6, 7 change rules, history and comments only: no runtime tests.
- Every PR: the formatting, spec, changelog and test-sleep checks listed under "Run now", on its touched files.
  `cargo clippy --all-targets -- -D warnings -A dead_code` on the touched crates for PRs 1, 3 and 5 (dead code allowed
  because of the pre-existing failure; the final-revision runs above cover the rest). PR 2's clippy was skipped: a
  renamed local and a message string only.

Skipped: end-to-end and desktop UI runs; nothing here changes the wire protocol's shape, a launch path, or anything the
end-to-end suites exercise beyond what the unit and route tests above cover.

## Review gate

- Each PR had a fresh independent code review (Opus 5.5, high effort). PRs 1 and 5 needed fixes (PR 1: a desktop test,
  timed-unmute dating, a leave mark racing a Mark unread; PR 5: the new test did not actually interrupt the report
  mid-write until rewritten); all were fixed. The rest passed with small wording fixes.
- Spec-compliance review: PR 1 three rounds (the second raised the unreachable-host question that blocked the plan; the
  third reviewed the option-B wording and its findings were fixed without another review round); PR 4 and PR 7 reviewed
  clean; PR 6 reviewed, its accepted-gap text widened for the quick switcher and reviewed again, and a last rule
  citation in a comment fixed without another round. PRs 2, 3 and 5 change no rule.
- Whole-stack spec-compliance review before delivery, in three parts. It asked for two fixes, both in PR 1: the
  mute-ending rule's summary (R-QCJP5) now names the clock-skew gap as well as the unreachable-host one, and the desktop
  session list's spec now records that it relies on how hosts publish held-back activity, so a later change there brings
  this code up for review. That second fix changes what future reviews look at, so the review of the host's rules was
  rerun on the fixed stack and came back clean. Everything else it found is listed above.

### Landing

#### What landed with it

This plan was the only one in its round. Since its stack was based, main gained two code changes:

- the plan permission-request-integrity (#5354 to #5426), about how direct-agent sessions show and answer permission
  requests;
- the plan acp-failed-session-uninstall (#5437), which lets a failed Antigravity (ACP) session report that its agent has
  ended, so Stop, Delete, Replace and Uninstall can treat it as ended.

Main also gained documentation and TODO.md changes and plan bookkeeping.

#5437 changed some of the same files as this plan: the helm's agent requests, its session listing and a test of its
database, the protocol crate, the host's request handling, and the desktop's session list tests. The two changes edit
different parts of them. #5437 added a flag to a failed session's status, and this plan never builds a failed status.
This plan's new seen-mark time is a separate field of the listing row. The mark it now sends when you leave a session
only fires for a running session. #5437's new desktop tests use only failed sessions, so they never see that mark. The
permission-request plan changed what answering in a direct-agent session sends. It did not change what the helm counts
as attention, which is what this plan's alert rules describe.

An independent review read main's changes and this stack against each other and found no interaction. Main added no
database schema step and no protocol version bump since the stack's base, so nothing needed renumbering.

The rebase's only conflict was in the triage archive, where each side had appended its own entries; the landing kept
both. Each PR's own patch is unchanged by the rebase.

#### Fixes made at landing

The spec-compliance review asked for six small text fixes. None changes behavior, so they were closed at landing without
another review: the rule and routing checks were rerun on the touched files and found nothing new.

- The "Read the session list" page still said a click in a session's terminal keeps its alert from being sent. Since the
  fourth PR (#5436), a click counts only when the program in the terminal reads the mouse, or when the session is open
  and waiting in the active window. For a blocked alert, where the session need not be waiting, the page promised too
  much. The landing removed "or click" from that sentence in #5436. The page's other clause still covers clicks in an
  open, waiting session.
- The one-line summary of the rule on the shared seen record now says that no mark time is recorded while the session's
  host is unreachable. This is the answer given to this plan's earlier block. The rule's detail already said so, but the
  summary alone read as if every mark records a time.
- Four code comments from the first PR (#5427) said a seen mark always records the helm's time, or mentioned "an older
  helm", which cannot happen because the app only talks to the helm it ships with. They now say a mark records its time
  only while the session's host is reachable.

#### Review

The cross-plan review and the spec-compliance review ran on the rebased stack. The spec-compliance review ran in three
parts: the helm's rules, the host's and protocol's rules, and the desktop app's rules with the change as a whole. All
three found every rule the plan edits matching its approved wording and the answer to the earlier block. No rule was
violated. Their only requests were the six text fixes above.

The reviewer of the desktop part lost part of its working context after it had made all its judgments. It did not
re-read the rules afterwards, as the review's procedure asks, but it made no further judgments either. Its findings
agree with the other two parts.

#### Things the report should now say differently

- The report says only the "Read the session list" page changed, in the first PR, and that its lines about clicking in a
  session's terminal stay true. The landing also changed that page in the fourth PR (#5436), as described above.
- The report lists, among optional wording leftovers, two comments that mention "an older helm". The landing fixed
  those, and two more comments that said a seen mark always records the helm's time.

#### Checks

Main gained code since the stack was based, in some of the same files, so the combination was tested at landing. Runtime
tests and clippy ran on the SSH test worker (arm64 Linux) on the rebased stack before the landing's text fixes. Each
test run went through the test recorder with the pinned nextest, and the run IDs are the recorder's:

- `cargo clippy --workspace --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary's feature set), both
  without `-D warnings`: only the warning main already has (the helm's unused notification-settings save);
- the helm's library tests, `cargo nextest run -p farhelm-helm --lib`: run `abaa013d`, 2126 passed;
- the desktop's session list and session pane tests, `cargo nextest run -p farhelm-gui --lib` with a filter selecting
  the tests whose names start with `session_list::` or `session_pane::`: run `165f5c86`, 868 passed;
- the protocol crate's library tests, `cargo nextest run -p farhelm-proto --lib`: run `c6885d7e`, 363 passed;
- the host's request-handler tests, `cargo nextest run -p farhelm-supervisor --lib` filtered to `service::handlers::`:
  run `39051714`, 98 passed;
- the end-to-end agent listing tests, which run `farhelm agent notify` through a real helm and host,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^agent_listing_real_stack::/)'`: run `dd6481fb`, 10 passed.

The landing's fixes changed only comments, one rule summary and one docs sentence, so these runs still cover the merged
code.

Locally, on the rebased stack before the fixes, and again after them where noted:

- `python3 -B scripts/spec-for check`: 0 errors and 238 warnings, the same as main. After the fixes, the touched files
  raised no new warning, and the routing of the stack's rules was unchanged.
- `cargo fmt --all -- --check`: clean, also after the fixes.
- `dprint check` on the changed Markdown and JSON files, and on the part of the triage archive this stack appends:
  clean, also after the fixes.
- `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays.
- `python3 scripts/check-agents-md.py`: 0 errors.
- the docs website build: clean, also after the fixes.

Skipped: the full workspace battery, the desktop end-to-end smoke and the GUI golden screenshots. The targeted runs
cover every area where the stack and main's changes meet: the helm, the protocol, the host's request handling and the
desktop's session list. The desktop changes are to when a row counts as seen, not to how anything is drawn, and the
golden scenes' rows carry no seen-mark time. Hosted CI runs only on demand and was not run.
