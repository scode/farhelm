## What this was about

For a directly integrated (ACP) agent such as Antigravity, prompts typed while the agent was busy used to wait in two
places: a queue in the desktop app and a second one on the session's host. That split made `/clear` discard each side
separately without a transaction, reported two discard counts, lost the app-side queue when you switched sessions or the
app restarted, could bring back discarded prompts from an older saved copy of the host's queue, and was behind three
triaged review findings (a reconnect sending a queued prompt out of order, a missing zero count, a dropped prompt that
still looked held). The TODO entry asked for one queue and nothing else unless the user experience needed the split.

You decided at planning: the single queue lives on the host's supervisor (the desktop app keeps none, the helm only
relays); Escape in an empty editor takes the newest queued prompt back into the editor instead of dropping it, ignores a
press that arrives after the prompt already went, and never cancels a turn while it does so; taking a prompt back counts
as attention on the session (it silences alerts and clears the blocked mark); and you approved the new wording of the
prompt-queue, `/clear`, alert and status-row rules.

Where the queue lives matters for what survives below: an ACP agent runs inside a small Farhelm process on its host,
which keeps the agent's transcript in memory. The queue is now kept there too, so it survives anything that process
survives (a restart of the host's supervisor, closing the app, a lost connection) and nothing it does not (a reboot of
the host).

What the plan built, in three PRs:

- Enter in a connected session now sends the prompt straight to the host. The host queues it while the agent is
  starting, waiting for approval, ending a cancelled turn or opening a new conversation, and sends queued prompts in
  order as soon as the agent can take them. The queue keeps its existing limit of 16 prompts and 128 KiB in all. Every
  window shows the same queue, and it survives switching sessions, closing or updating the app, a lost connection and a
  supervisor restart. Enter while disconnected, or with the queue full, refuses with a note and keeps the draft and its
  attachments. Prompts still waiting in the old app-side queue when you update to this build are lost, as an app restart
  always lost them before.
- Escape takes the newest queued prompt back, text and attachments, into an empty editor; a `/command` comes back as the
  prompt typed, not a command to run. If you started typing or attaching meanwhile, your draft is left alone and a note
  names the prompt (it is in the prompt history) and says how many files to attach again. The host confirms a take-back
  only after it has saved it, so a later recovery cannot bring the prompt back.
- `/clear` discards the whole host queue at once, saves that, then reports one count of prompts and attachments. It no
  longer disconnects the windows watching the session just because it discarded something.
- A protocol version bump (to 106) carries the queue to the app; saved sessions from older builds keep loading.
- End-to-end tests cover the queue surviving a window reconnecting and a supervisor restart, take-backs (including one
  that arrives too late and must not cancel the running turn), and `/clear`'s single saved discard. The four user docs
  pages that described the old app-side queue were rewritten, the TODO entry was removed, and the three review findings
  were retired as superseded.

What execution found that the plan did not anticipate:

- **The session's Restart action now names the prompts it drops.** Restart still starts the agent with an empty queue,
  as the plan said, but a warning in the carried-over transcript names each prompt the earlier run still held, so
  nothing queued disappears silently. Before, the desktop app named those prompts from its own queue; with that queue
  gone, the host does it.
- **In one rare case a prompt you took back or cleared can still reach the agent; the warning for it was kept.** The
  plan said to remove this warning once saving came before confirming. But if the supervisor's connection to the agent's
  process drops after you press Escape or send `/clear` and before the change is saved, the change is never confirmed,
  and once the supervisor reconnects to the still-running agent those prompts may still go out. The transcript then
  shows a warning saying so; it now covers take-backs as well as `/clear`.

## Things you should know

- **Escape does nothing while a refused prompt is the last thing you sent.** The host refuses a prompt when the agent is
  not keeping up with reading what Farhelm sends it (a backlog, not the broken input described two items down). The
  prompt keeps showing `sending…` below the transcript. As soon as a later prompt of yours reaches the host, the refused
  one comes back into an empty editor, the same way a prompt you take back does. If you send nothing after it, it stays
  `sending…` until the session reconnects, when it comes back into the editor (or is named in a note if you have typed
  something since); it is not lost. Escape does nothing while it waits; before this change Escape cancelled the turn in
  that state. Ctrl+C still cancels. I did not ask about this because it follows from your decision that Escape over the
  queue never cancels a turn: the app cannot tell a refused prompt from one still on its way to the queue. If you would
  rather Escape cancel there, that is a small follow-up in the desktop app.
- **A host reboot now loses queued prompts without naming them.** A reboot ends the process that holds the queue, so the
  queue goes with the transcript, and no warning names the lost prompts. Before this change the desktop app still held
  its own queue and named such prompts when the session came back. The Restart warning above covers the other cases,
  except one rare one listed under follow-ups.
- **If Farhelm can no longer write to a running agent (its input pipe broke), queued prompts stay queued until the agent
  exits.** Each prompt sent meanwhile gets a warning that it was not delivered, and when the agent exits the rest are
  dropped with a warning each. The plan listed this among the cases that empty the queue; I read that as the existing
  exit cases and did not add an immediate drop. Emptying the queue at once would be a small follow-up.
- **When two windows take the same prompt back at the same moment, both get it back.** Each restores it into its own
  editor. Only one copy was queued; if you then send it from both windows, it goes to the agent twice.
- **Two of the plan's test bullets are covered by unit tests only.** The end-to-end tests talk to the supervisor
  directly and run no helm, so "taking a prompt back clears the blocked mark" is covered by the helm's own unit tests,
  and "a take-back survives the agent connection dropping before it is saved" by supervisor unit tests. The end-to-end
  tests also cannot tell "saved before shown" from "shown, then saved a moment later" (a deliberately broken build that
  reversed the order still passed them), so they make no claim about that order; supervisor unit tests do.
- **`scripts/check-agents-md.py` warns that this plan's own file cites the removed TODO entry.** Code PRs do not edit
  plan files; the warning goes away when the plan file is retired.

## Open questions and possible follow-ups

- If the agent's process dies, the supervisor still knows which prompts it held, and Restart names them. If that
  relaunch then fails, those prompts are lost without being named. Rare; worth a follow-up only if it shows up.
- Clippy with warnings denied fails on the helm crate, on a notification-settings function that only tests call. It
  fails the same way on the stack's base and no PR here touches it; removing or test-gating the function would let that
  check pass again.
- A helm-level test that relays a take-back through the helm and checks that the session's blocked mark clears would
  cover the blocked-mark item left to unit tests. The other one (a take-back when the agent connection drops before it
  is saved) needs a fault the end-to-end harness cannot inject, so the supervisor unit tests are where it belongs.
- A test that a take-back and a prompt sent right after it, from the same window, reach the host in that order. The app
  infers that an older prompt was refused when a newer one from the same window is accepted, which is only sound while
  the host takes them in order.
- The final review left three wording items, none affecting behavior: the session list's spec history has no line of its
  own for taking a prompt back counting as attention (the main history records your approval); one desktop code comment
  still says a hidden session view "holds its queue"; one desktop rule mentions keeping a hidden session's view alive
  for unsent work but not for notes.

## PRs

- [#5605](https://github.com/scode/farhelm/pull/5605/changes): protocol 106, the supervisor's single queue with saved
  take-backs and `/clear`, take-backs counting as attention, the desktop app showing the host's queue as it changes.
- [#5607](https://github.com/scode/farhelm/pull/5607/changes): the desktop app's own queue removed, Enter sending at
  once, Escape taking prompts back, Restart naming held prompts, product and desktop rule updates.
- [#5608](https://github.com/scode/farhelm/pull/5608/changes): end-to-end tests, the user docs pages, the TODO entry
  removed, the three review findings retired.

## Checks

Run (all tests through the test recorder; failed runs are kept). Each run selects the direct-agent tests of the crates
the PR changed:

- #5605:
  `cargo nextest run -p farhelm-proto --lib -E 'test(/^direct_agent::/) | test(protocol_version_is_pinned_at_106)'` (run
  23bb2c0e, 25 passed);
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/) | test(/^service::direct_stream/) | test(/^service::core::tests::direct_agents/)'`
  (907bf961, 298 passed; after the code review's fixes, the only ones that changed behavior and all in the supervisor,
  c1fd4847, 299 passed); `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'` (3b8ed03a, 303 passed);
  `cargo nextest run -p farhelm-helm -p farhelm-helm-client --lib -E '(package(farhelm-helm) & test(/attention/)) | (package(farhelm-helm-client) & test(/direct_agent/))'`
  (86ff7f23, 22 passed), filtered because this PR changed only the helm's attention classification and the helm client's
  direct-agent stream.
- #5607: `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::) | test(terminal::set::)'` (af39ff96, 442
  passed; a wider selection than #5605's, since this PR also changed when a hidden session's view is kept; earlier
  failing runs 10236d1e, f538ad1d, fb2519a5, 3185f937 and fc3babcb were test-side and fixed);
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent::) | test(service::direct_stream) | test(service::core::tests::direct_agents)'`
  (d3390e80, 303 passed; bc11a51d did not compile and was fixed);
  `cargo nextest run -p farhelm-proto --lib -E 'test(direct_agent::)'` (071cf26a, 25 passed), which includes the tests
  that pin each protocol message's shape.
- #5608: `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/)'` (9b5363c2, 24 passed: the whole
  direct-agent module at the stack's tip, which also covers #5607's end-to-end test edits). Run 2d2188bd failed on a
  test-side assumption (a second window attaching takes the session over) and was fixed. Three deliberately broken
  builds: f555d41c and 386d7c48 failed as intended (the tests catch a late take-back being refused and a needless
  disconnect), e7470289 passed, which is why the tests make no "saved before shown" claim. Run 851f401a was refused
  before running anything (the pinned test runner was not on the path).
- Every PR: `cargo fmt --all --check`; `cargo clippy` with warnings denied on the proto and supervisor crates (clean),
  on the helm crate (fails only on the function above), and at the stack's tip on the desktop crate with tests (clean)
  and on the end-to-end test crate (clean with only unused-code warnings allowed, since it builds the helm and would
  otherwise stop on that same function); the test sleep check; `scripts/spec-for check` (0 errors);
  `scripts/check-agents-md.py` (0 errors); `dprint check` on changed Markdown; `releasing/check-changelog.py format`.
  #5608 also: the website build (`bun run build`, with its link check).

Reused: after the final fixes, #5605 and #5607 changed only spec and history text, and #5608 only a docs sentence and
spec citations. So each run above still covers the code at the delivered heads: the #5605 runs tested its code as
delivered apart from comments (the desktop, proto and helm runs predate the review fixes, which changed only comments
outside the supervisor), the #5607 runs tested its code as delivered apart from comments, and run 9b5363c2 tested #5608
as delivered apart from that docs sentence and the citations. The website build is reused because no link or heading
changed after it.

Skipped: the full workspace battery and the real-agent tests. The change is confined to the direct-agent queue. The
desktop app's side of it (Enter, Escape, the notes, the `sending…` row) is covered by its direct-agent unit tests, which
drive the view with key presses and check what it draws and sends; the supervisor's side by its unit tests and the
end-to-end module. The protocol bump needs no compatibility testing beyond the message-shape tests: Farhelm keeps no
translation between protocol versions (both ends must run the same one), so there is no cross-version path to exercise.

## Review gate

Each PR passed its code review (a fresh Opus 5.5 reviewer at high effort). All findings were fixed, or, where a finding
asked only for something to be written down, recorded here; the end-to-end findings led to the narrower "saved before
shown" claim above.

Spec compliance: #5605 and #5607 were each reviewed against the specs before their first push, and #5607 was reviewed
again on the parts its fixes changed. The whole stack was then reviewed in full, which also served as #5608's own
review. It found nothing that needs your decision. Its fixes were wording only: Escape over a prompt the agent takes at
once, the desktop app's input reaching only the connection it was sent on, two rule summaries brought in line with their
detail, and one history sentence that gave a reason for your approval that you never stated. They were not reviewed
again: the repository's review rules (`.agents/spec-compliance-review.md`, "Repeating a review") close wording fixes
locally when they follow from text that was already reviewed and bring in no new rules to review, which a check
confirmed. So: reviewed in full, then corrected locally.

### Landing

#### What else landed, and how it met this plan

Since this plan's stack was based, main gained six plans besides bookkeeping:

- direct-agent-supervisor-lifecycle: how a directly integrated agent's runtime is published, closed and re-adopted
  around Restart, Delete, an orderly supervisor stop and the startup reclaim.
- codex-profile-launches: Codex launches carry Farhelm's settings in a per-session profile; it took protocol version
  106.
- config-export-import: exporting and importing the configuration in Settings.
- delete-leftover-agent-runs: Delete and Replace end a leftover agent run in a host no runtime holds.
- direct-agent-test-gaps: tests and fake-agent changes around directly integrated agents and the `/clear` checkpoint,
  including a new end-to-end test of cancelling a turn that a mid-turn prompt started.
- maintainer-harness-tooling: maintainer test tooling only.

This plan was the only one in the round. Because main had already taken protocol 106, the landing moved this plan's
protocol bump to 107: the executor's report says "to 106", which is no longer true; desktop apps and supervisors must
now both be at 107 to talk. The rebase also had to join text that both sides edited in the supervisor's direct-agent
specs (main's new sentences about a failed Restart or Delete and the stop's wait, and the plan's sentence about
take-backs), both sides' test lists in the same rules, the main spec history, the end-to-end direct-agent tests (main's
new cancel test beside the plan's prompt-queue tests) and the shared bookkeeping files, keeping both sides each time.
Apart from the renumbering and rewrapping, each PR's own changes were identical before and after the rebase.

The cross-plan review, the monitor's and an independent one, found one interaction: main and this plan had each added a
helper with the same name to the end-to-end direct-agent tests, which merged without a textual conflict but stopped that
test binary from compiling. The landing removed main's copy in #5608; the plan's version serves main's callers
unchanged. Nothing else interacted: the queue's ids, take-backs, saved discards and the warnings Restart gives for held
prompts hold on main's new lifecycle paths (a failed Restart republishing the old run, a runtime closed as the stop
begins, a re-adopted host), and main's new direct-agent tests still describe true behavior.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in four shards. Two found everything compliant. The other two asked
for four text fixes in this work, all in #5607 and none changing behavior:

- The product rule for the prompt queue now again says that each press of Escape or Ctrl+C does one thing. You confirmed
  that on 2026-12-12 for held keys, after the wording you approved at planning was written, and the approved summary had
  dropped it. The spec history notes that this clause sits beside your approved words.
- The same rule's detail again says that a prompt still on its way from the app never goes to a run that replaces the
  old one, which you approved on 2026-12-12; the plan had left that promise only in the desktop app's own rule.
- The desktop app's summary of when a prompt comes back no longer suggests that a take-back cut off by a reconnect
  always returns to the editor: it returns only when the agent's transcript shows it never went, as the detail says.
- The desktop app's spec history entry for the retired send gate now records the gaps main actually had, rather than
  gaps that existed only partway through this stack.

Each fix was checked against the rule detail and code it follows from, routed nothing new and passed the spec checker,
so they were corrected locally without another review. So: reviewed, then corrected locally.

#### Things you should know

- **Two prompts with the same content on their way at once can be confused.** The desktop app's spec records a new
  accepted gap the report does not mention: when two prompts with identical text and attachments are on their way to the
  host at the same moment (say from two windows), the host's answers cannot tell them apart, so a prompt the host
  actually took can come back as not taken, and sending it again delivers it twice. The reviews judged it narrow and in
  line with your planning decisions; changing it would mean giving each prompt an id before it leaves the app.
- **Clippy with warnings denied fails on main itself**, on an unused notification-settings function in the helm that
  only tests call (from the configuration export work). The executor's report names it; it predates this round and no PR
  here touches it.

The reviews also recorded points that need nothing now: a desktop code comment still says a hidden session view holds
its queue; two queued review-feedback items still describe the app's old local queue; a few spec size notes are out of
date; and the restart docs page does not mention the warnings Restart now gives for dropped prompts, which the session
docs page covers.

#### Checks

Checks run now, on the plan's rebased stack before the landing's fixes:

- On the arm64 Linux test worker, through `python3 scripts/record-test-run.py`: farhelm-proto's library tests
  (`cargo nextest run -p farhelm-proto --lib`, 6f4ed411: 370 passed), the supervisor's direct-agent tests
  (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/direct_agent/) | test(/direct_stream/)'`, 6abeda63: 324
  passed, main's new lifecycle tests included), the desktop app's (`cargo nextest run -p farhelm-gui --lib` filtered to
  the direct-agent, terminal-set and session-pane tests, 81545353: 686 passed) and the helm's
  (`cargo nextest run -p farhelm-helm -p farhelm-helm-client --lib` filtered to the helm's attention and session-list
  tests and the helm client's direct-agent tests, b0a6f3bb: 25 passed); `cargo build -p farhelm --bins`. The end-to-end
  direct-agent module did not compile (the duplicate test helper the landing then removed), and
  `cargo clippy --workspace --all-targets -- -D warnings` stopped on the helm warning already on main.
- Locally: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the changed files; the
  changelog lint; `python -B scripts/check-test-sleeps.py` (0 unexplained); `python3 scripts/check-agents-md.py`; the
  docs website build with its link check.

Checks run now, after the fixes: on the test worker, `cargo clippy --workspace --all-targets` (clean apart from that one
helm warning already on main) and, through the recorder, the end-to-end direct-agent module
(`cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/)'`, b720bf47: 27 passed; one test that checks the
launch protocol under a zsh login shell skipped itself because the worker has no zsh); locally, every check in the
previous item again.

Reused: the worker's library test runs above. The fixes changed only spec text and one end-to-end test helper, which
none of those runs build.

Skipped: the desktop app's screenshot goldens, since none shows the direct-agent view and the stack's only change under
the components module is rule text; the full test battery, because the runs above cover every crate the plan changed and
the areas where main's changes meet it.
