### Since the last review

This plan came back after the landing review blocked it. The executor had written three new accepted gaps into the spec
(known limitations recorded as accepted), and neither the plan nor any decision of yours covered them. The landing
monitor answered the block on your behalf on 2026-12-13 with option 1: accept all three, and fix one rule summary. This
round did only that. No code changed, and no PR was added or dropped.

- PR #5382 changed: one spec summary was corrected, with no change of behavior. The desktop holds back a key that could
  start a two-key shortcut, and replays it once no shortcut follows. The new rule about telling a fresh press from a
  held key's repeat has one exception for such a replayed key: the check reads the key press before it rather than its
  own. The rule's full text and the code already worked this way; only the one-line summary left the exception out
  (R-7H6BW).
- PR #5426 changed: the spec history now records each of the three gaps as accepted, naming the landing monitor's answer
  on your behalf as the decision. The gaps themselves are under "Things you should know". In this repository a history
  entry like these is what marks a rule as confirmed, and each entry says plainly who decided.
- All nine PRs were rebased onto the current `main`, which had gained only documentation, plan and changelog changes
  since the stack's earlier base. The only conflicts were in the triage records, the review feedback index, spec history
  files and one test file where both sides added entries at the end. Each was resolved by keeping both sides.

### What this was about

A direct agent (today only Antigravity, over ACP) asks permission before it runs a command or edits a file. The desktop
shows the question in a bar under the editor, with Deny, Allow once and Allow always. The trailing review found nine
ways the answer could approve something other than what the user saw, or something the user never saw at all. You
decided in triage to fix all nine, and each fix is its own PR:

- Two commands with the same agent-side ID could swap details. An agent may reuse a tool-call ID once the call ends, and
  a restarted agent may number its calls the way the earlier run did. Because the supervisor used that ID as the call's
  identity, a later call could pick up an earlier call's drawer, fold state and question details.
- The question could show a cut-off diff or command, leave out paths, or show an earlier version of the change. The
  details came from the transcript, which is cut to size and can be trimmed away on reconnect.
- With a request waiting, pressing Enter to send an attached file with no text answered the request with the highlighted
  choice, which is Allow once by default. A shortcut letter could answer it too.
- A key still held from filtering the /model menu could answer on its next auto-repeat after a click emptied the editor.
  A held "a" picked Allow always.
- After a recovery, the supervisor could re-send a request under an ID the bar had already shown, with its answers
  reordered or a different request in its place. The bar kept the old shortcuts and a 400 ms safety delay that had
  already expired, so a rejection key could approve.
- The question and the drawer showed only a command's first line, so the later lines of a multi-line command were never
  on screen before Allow.
- Long output could trim away the transcript rows the question read its details from while the question was still
  waiting.
- After a supervisor restart, a large tool event could vanish or revert to an earlier version. A request saved by an
  older build offered only refusals and said nothing about why.
- When Restart continued a conversation by replaying it, a call the earlier run had been stopped in the middle of stayed
  "running" in the new run. A new request that reused its ID then showed the old run's command.

All nine are fixed as specified. Every request now carries its own exact action, shown whole. Keys and clicks act only
on the request exactly as it is on screen, and only on a fresh press. When the action cannot be shown whole, the request
is turned down with a warning instead of shown in part.

### Things you should know

- Three accepted gaps are now decided, by the landing monitor's answer on your behalf of 2026-12-13. Each is also in
  TODO.md under "Plan decisions to revisit". Revisiting any of them is a follow-up and does not stop this plan. None of
  them changes what an approval approves:
  - A drawer you folded or opened can go back to its default, or pass its state to another call. This takes the process
    that keeps the agent running while the supervisor is down to discard output (more arrived than it buffers while
    nothing was attached), and then the supervisor to stop twice within about two seconds of picking the run back up.
    Closing this would mean numbering calls by their position in the agent's output.
  - Rows can jump once under a reader who has scrolled up. This happens when Restart, or starting a saved conversation
    by name, replays a conversation that ends with a read, search, fetch or thinking step the earlier run left running.
    Farhelm reports that call cancelled and folds its drawer in the same step that makes the agent ready, so the rows
    below move up by the drawer's height. The same jump already happens when a replayed update lands on a call that is
    not the newest. Closing it would mean making the transcript keep a scrolled-up reader in place across that fold, or
    reporting the cancellation as a separate update.
  - Calls in a session saved by an older build can lose their link to the agent's later messages after an update. Older
    builds sometimes gave a call a made-up ID of Farhelm's own (`id-` followed by 24 hex digits). After an update,
    Farhelm cannot tell such an ID from a real agent ID of the same form. So a call still running at the update whose
    real ID happens to have exactly that form loses its link. A permission request about that call is turned down with a
    warning rather than shown without its command. A call that had already ended in that saved session keeps its final
    state and ignores late messages about it. Closing it would need a different matching rule for sessions saved by
    older builds, for a one-time case after an update that already fails toward turning a request down.
- Some requests can now only be refused, or are cancelled outright with a warning in the transcript. This happens when
  the action is too large to hold whole, when it holds content Farhelm cannot show, or when the request is about a call
  the supervisor kept no details for, usually a call left running across an update. A request saved by a build from
  before this work also falls here after an update: it stays visible but offers only refusals, and it now says why once.
  Before this work these requests could be approved with partial details.
- The supervisor's saved state for a direct agent moves to a new checkpoint format (format 3). Formats 1 and 2 are still
  read, so an update in the middle of a turn keeps working. This collides with the queued direct-agent-runtime-stability
  plan, which also assumes format 3 is free and also asks the restore to validate tool-call IDs. This work already does
  that validation. That plan has not started, so it will have to take the next format number and drop its duplicate
  validation step (see the follow-ups).
- Linux input-method users get a change of behavior. A plain letter committed by an input method (IBus, fcitx5) carries
  no native key identity, so the desktop cannot tell a fresh press from a repeat. Such a letter now types into the
  editor instead of answering. Those users answer with Alt+digit, the arrows plus Enter, or a click. Your approved
  wording says both "single keys answer only while the editor is empty" and "holding a key never selects an answer";
  where the two cannot both hold, the executor chose the second. This has not been checked on a real IBus or fcitx5
  desktop, and the key hint still lists y/a/n to those users. For the same reason, the desktop's test automation (which
  drives the app in end-to-end tests and screenshots, and is not in release builds) cannot answer with plain keys
  either.
- For every user, holding an arrow key no longer walks the highlighted answer, since the next Enter would send whatever
  the repeat landed on.
- An attachment that is still uploading does not count as a draft, so Enter and the shortcut letters still answer while
  a file is uploading. Only finished attachments count, as the attachments spec defines a draft. Escape and Ctrl+C also
  still treat an editor holding only attachment chips as empty.
- When two waiting requests share an answer ID, or two choices of one request do, the supervisor takes the first match.
  The bar therefore makes such a choice do nothing, but it still looks clickable.
- A request that arrives while a conversation is being replayed is turned down with a warning. Replays happen on
  Restart, or on starting by name an Antigravity conversation that cannot simply be resumed. Before a replay starts, any
  request still held from a failed resume attempt is withdrawn, also with a warning. In both cases there is no way to
  tell the request apart from one about a replayed call. A checkpoint an older build wrote in the middle of a replay
  keeps its waiting request after an update, but that request has no saved action, so it can only be refused.
- Every message the supervisor sends a viewer has a size limit. A large tool call is now shortened to fit that limit as
  a whole, its list of touched files included, instead of being dropped or reverting to an earlier version. When a
  call's output has more than 64 separate pieces (files and output parts), the drawer ends with a marker such as "… [12
  paths and 3 parts not shown]". Two other kinds of event are still not fitted: the session description and the agent's
  plan can still exceed the bound, and after a supervisor restart they become the "unreadable" notice. Those were left
  to direct-agent-runtime-stability, which owns that area and already plans to fit both.
- `main` is at wire protocol 105, which has not shipped. This stack makes no protocol bump. The second PR adds a
  protocol rule under 105: both ends must shorten a long diff the same way, dropping only unchanged lines the viewer
  would not draw. If 105 ships before this lands, the rule moves to the next protocol version and the version is bumped.
- The changelog entry amends the unreleased Antigravity (ACP) fragment, since the whole ask bar has shipped only in
  release candidates.

### Open questions and possible follow-ups

- Record a decision on direct-agent-runtime-stability, before it runs, to use the next checkpoint format after 3 and to
  drop its tool-call ID validation step, which this work already does. I recommend doing so.
- Should an attachment that is still uploading count as a draft? If it does, Enter during an upload no longer answers
  the request: it waits for the upload, or sends once the upload finishes. If not, an Enter meant to send a file can
  still approve. I recommend counting it, since the user meant to send. It needs your call because the spec's definition
  of an empty editor is your approved wording.
- Is the input-method behavior what you want? The alternative, letting a committed letter answer when it is not a
  repeat, needs a way to tell the two apart that Wayland input methods do not give today. I recommend keeping the
  fail-closed behavior, plus a follow-up to check it on a real IBus or fcitx5 desktop and to stop listing y/a/n in the
  hint there.
- Should the 400 ms safety delay restart when you return to a session whose view the desktop kept alive in the
  background (a behavior `main` gained separately, not from this plan), when a dimming overlay lifts, or when the tab is
  shown again? Today a key pressed in the first 400 ms after any of those can answer a question that was on screen
  before you left. Restarting the delay closes that window. Leaving it as is keeps your approved rule that an unchanged
  redraw leaves the delay alone. I recommend restarting it, which needs your approval because it changes that rule.
- Antigravity can also describe a call in a second, unstructured field of its request (ACP's "raw input"). Farhelm does
  not show that field. If Antigravity ever puts a command only there and titles the request with a summary, the question
  would show the summary alone and could be approved. It is unknown whether Antigravity does this. I recommend a
  follow-up to capture real Antigravity permission requests and check.
- The desktop draws a change that touches only whitespace (tabs against spaces, or line endings) as no change, so such
  an edit can be approved with nothing visibly changing. This predates the plan. I recommend a TODO entry.
- A choice that does nothing because its ID is ambiguous still looks clickable. I recommend a small TODO entry to draw
  it disabled.
- Smaller items I recommend leaving unless they come up in use:
  - When a request ends, the transcript keeps a record of it to name the answer chosen, and that record can silently
    drop choices with very long IDs. The live question is unaffected.
  - When several older-build requests wait at once, they all get the same warning text.
  - If a replay that follows a failed resume also fails, the restored transcript lacks the withdrawal's warning, though
    nothing waits on that request any more.
- Two documentation pages about direct agents (working in a session, and the Antigravity page) could mention that a
  request too large to show whole is turned down with a warning. Optional.

### The PRs

- [#5354](https://github.com/scode/farhelm/pull/5354/changes): each tool call gets its own identity, so calls with the
  same agent ID keep their own details and endings (outcome: carried tool identity).
- [#5367](https://github.com/scode/farhelm/pull/5367/changes): each request carries its whole action, and one that
  cannot be shown whole is cancelled with a warning (outcome: ask-bar truncation and update loss).
- [#5371](https://github.com/scode/farhelm/pull/5371/changes): an attachment-only prompt is sent instead of answering
  (outcome: attachment Enter approves the ask).
- [#5382](https://github.com/scode/farhelm/pull/5382/changes): only a fresh keypress answers (outcome: held key approves
  the ask).
- [#5387](https://github.com/scode/farhelm/pull/5387/changes): keys and clicks act only on the request as presented, and
  the delay restarts on any change (outcome: stale rendered ask).
- [#5395](https://github.com/scode/farhelm/pull/5395/changes): multi-line commands are shown whole in the drawer and the
  question (outcome: multi-line tool title truncated).
- [#5403](https://github.com/scode/farhelm/pull/5403/changes): the question keeps its details past transcript trims, and
  a resolution releases every copy (outcome: trim evicts the pending ask's tool).
- [#5418](https://github.com/scode/farhelm/pull/5418/changes): large tool events survive restarts as shown, and
  older-build requests say why they can only be refused (outcome: checkpoint permission details).
- [#5426](https://github.com/scode/farhelm/pull/5426/changes): a replayed run's calls are forgotten after the replay
  (outcome: approval shows the previous run's details).

### Checks

Every runtime test run went through the test recorder with the pinned nextest. The commands below are what it ran,
without its own configuration flags, and the run IDs are the recorder's.

Run now, at the rebased stack's tip (the commit PR #5426 points at):

- The supervisor's direct-agent and direct-agent service tests together with the protocol crate's library tests,
  `cargo nextest run -p farhelm-supervisor -p farhelm-proto --lib -E 'package(farhelm-proto) | test(/^direct_agent::/) | test(/service::core::tests::direct_agents::/)'`
  (run 73471d34, 597 passed).
- The desktop's direct-agent, focus and actions tests,
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^focus::/) | test(/^actions/)'` (run
  72c47124, 241 passed).
- `cargo fmt --all -- --check`;
  `cargo clippy -p farhelm-supervisor -p farhelm-gui -p farhelm-proto --all-targets -- -D warnings`, covering the three
  crates the stack changes; `python3 -B scripts/spec-for check` (no errors); the changelog format check; and dprint on
  the changed spec and history files.

Reused, from the earlier round (each PR at its final code there, up to the earlier tip 49ca5bfa), for the PRs below the
tip: per PR, `cargo fmt --check`, `cargo clippy` with `-- -D warnings` on the crates the PR changes, the test-sleep
check, `spec-for check`, `check-agents-md`, the changelog format check and dprint. The rebase changed no PR's code. Each
PR differs from its earlier version only in the bookkeeping and history files that conflicted, in tests `main` had added
at the end of one shared test file, and in the two spec edits above. The test runs at the tip cover that test file.
Every regression test in the stack was shown in the earlier round to fail without its fix.

Skipped:

- The test-sleep check now: no test changed in this round apart from the merge of `main`'s own tests, which `main`
  already checked.
- The end-to-end direct-agent tests: the stack changes nothing in the command-line or helm crates they drive, and the
  supervisor code under them is covered by the runs above.
- The full test battery, the installer, provisioning and desktop end-to-end tests, and the GUI golden screenshots:
  nothing they cover changed beyond what the targeted runs cover, and no golden scene shows a direct agent.
- CI: it runs only on demand, and nobody asked for it.

### Review gate

In the earlier round, every PR had an independent code review and, where it edited a spec, a spec-compliance review
before its first push. The whole stack then had a spec-compliance review that led to one behavior fix (re-reviewed
clean) and two summary corrections, which were checked against the rules' full text and the code and run through the
spec checker, without another review.

This round's history entries record the confirmation of rules, so the whole stack was reviewed again for spec compliance
from its new base to its tip, by two fresh reviewers splitting the rules between them, with coverage complete. Both came
back clean: reviewed clean at this revision, with no fixes after it. Record-only notes worth knowing:

- The protocol 105 allowance above holds only while 105 is unreleased.
- One paragraph of the Antigravity changelog fragment runs past the wrap width. The release curation rewrites fragments
  anyway.
- Two comments in the desktop's transcript code say the supervisor answers the first request with a shared ID, which no
  rule states. The bar's refusal of shared IDs does not rely on it. Left as is.
- A pre-existing rule elsewhere in the supervisor's direct-agent contract cites its test with a stray leading `/`. This
  stack did not introduce it.

### Landing

#### What landed with it

This plan was the only one in its round. Since its stack was based, main gained one code change: the plan
acp-failed-session-uninstall (#5437). It lets a failed Antigravity (ACP) session report that its agent has ended, so
Stop, Delete, Replace and Uninstall can treat it as ended. It changed the same supervisor files as this plan: the
direct-agent runtime, the service code that starts direct agents, and their tests. It also changed the protocol's
session listing, the helm's Uninstall check, and the desktop's session list (Delete, Stop and Replace), none of which
this plan touches. Main also gained two TODO.md changes (a wording fix and a new follow-up entry) and plan bookkeeping.

An independent review read main's changes and this stack against each other and found no interaction. Each run of a
direct agent now gets a random tag of its own for numbering its tool calls. That tag is kept in the agent's saved state.
It is separate from the run identity that session listings show and that Stop, Delete and Replace check against, which
#5437 reworked and which comes from the process that keeps the agent running. This plan uses none of the names #5437
renamed or removed. Both changes add meaning to the wire protocol under version 105, which has not shipped, and neither
bumps it.

The rebase applied without conflicts, and each PR's own patch is unchanged by it.

#### Fixes made at landing

The spec-compliance review found one problem in the eighth PR (#5418), the one about keeping large tool events across
restarts. An agent's session description (its modes, settings and commands) or its plan can be larger than the size
limit one transcript event is cut to. Such an event was shown whole while the session ran. With the stack as delivered,
after a supervisor restart it was replaced by the notice "part of the earlier transcript could not be read and is not
shown". Before this plan it was dropped silently. The stack had also rewritten the supervisor's rule on saved state to
describe that loss, with no decision behind it, while the same PR set out to stop readable events from being lost on
restore.

The landing changed #5418's restore so that such an event comes back whole, as it was shown before the restart, and the
rule now says so. Events that Farhelm does cut to fit (text, tool calls, permission requests) are still held to the
limit on restore. The PR's test now checks that a session description and a plan over the limit are restored as they
were saved. The changed test was not run against the stack as delivered; its session description and plan are both over
the limit, which the delivered restore turned into the notice. Because this changes behavior, the part of the review
that covers those rules ran again afterwards, as a fresh review, on the fixed stack (below).

The session description and the plan are still not cut to the limit while the session runs. The queued plan
direct-agent-runtime-stability still plans to bound both. When it does, it will need to bound them on restore too. The
restore names in one place which kinds of event it holds to the limit, so that plan has to add both there.

#### Review

The cross-plan review and the spec-compliance review ran on the rebased stack. The spec-compliance review ran in two
parts. The part covering the desktop app, the ask bar's product rules and the change as a whole came back clean. It
confirmed that the answer of 2026-12-13 to this plan's earlier block was carried out. The three accepted gaps are
recorded in the spec history as the landing monitor's decision on your behalf, and the summary of the rule about telling
a fresh press from a held key's repeat names the replayed-key exception. The part covering the supervisor's and the
protocol's direct-agent rules found the restore problem above. After the fix, a fresh reviewer reviewed that part again.
It found the fixed restore and rule in line with the plan and the rest of the rules, and asked only that the edited rule
paragraph be rewrapped to the line width, which the landing did without changing any word. None of the reviewers raised
anything that needs your decision.

#### Things the report should now say differently

- The report says the session description and the agent's plan "become the 'unreadable' notice" after a supervisor
  restart when they exceed the size limit. They are now kept whole on restore. The rest of that item still holds: they
  are not cut to the limit, and direct-agent-runtime-stability owns that.
- The report's review section says the two spec reviewers came back clean with no fixes after them. At landing, one part
  of the review found the restore problem above, and the landing fixed it.
- The report says `main` had gained only documentation since the stack's base. That was true for the executor's round.
  By landing, main had gained #5437, described above.

#### Checks

Main gained code since the stack was based, in the same supervisor files, so the combination was tested at landing.
Runtime tests and clippy ran on the SSH test worker (arm64 Linux), each test run through the test recorder with the
pinned nextest; the run IDs are the recorder's.

On the rebased stack before the landing fix:

- `cargo clippy --workspace --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary's feature set), both
  without `-D warnings`: only the warning main already has (the helm's unused notification-settings save);
- the supervisor's library tests, `cargo nextest run -p farhelm-supervisor --lib`: run `8175bcaf`, 1962 passed;
- the desktop's direct-agent, focus, actions and terminal-set tests, `cargo nextest run -p farhelm-gui --lib` with a
  filter selecting the tests whose names start with `direct_agent::`, `focus`, `actions` or `terminal::set::`: run
  `038d68fd`, 421 passed;
- the protocol crate's library tests, `cargo nextest run -p farhelm-proto --lib`: run `5005796d`, 363 passed;
- the end-to-end tests of direct agents and of launches that failed before starting,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(/^launch_sentinel_error_status::/)'`: run
  `4941a785`, 31 passed, one of which skipped its check at runtime because the worker has no zsh; it checks a login
  shell's startup and is unrelated to this plan.

After the landing fix, which changed only the supervisor's checkpoint restore, transcript fitting, one test and rule
text:

- `cargo clippy --workspace --all-targets`, without `-D warnings`: again only main's warning;
- the supervisor's library tests: run `9f4c7867`, 1962 passed, the changed test among them;
- the end-to-end direct-agent tests, `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/)'`: run
  `41861f3c`, 21 passed, with the same unrelated zsh skip.

The desktop, protocol and binary-configuration runs above still cover the merged code: the fix touched none of what they
test. The re-review's line-width rewrap came after these runs and changed only the line breaks of one rule paragraph, so
they still apply.

Locally, on the rebased tip before the fix, and again after it where noted:

- `python3 -B scripts/spec-for check`: 0 errors and 238 warnings, both before and after the fix. The warnings match
  main's count. Main itself currently fails this check with 4 errors: this plan's goal file on main cites rules that
  only this plan adds, so the errors clear when it merges.
- `cargo fmt --all -- --check`: clean, also after the fix.
- `dprint check` on the changed Markdown, MDX and JSON files, and on the part of the triage archive this stack appends:
  clean. The rule paragraph the fix edited was then rewrapped with `dprint fmt`.
- `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays. Not re-run after the fix, whose test change
  adds no waits.
- `python3 scripts/check-agents-md.py`: 0 errors.
- the docs website build: clean.

Skipped: the full workspace battery, the desktop end-to-end smoke and the GUI golden screenshots. The targeted runs
cover every area where the stack and main's change meet: the supervisor's direct-agent code and the protocol. Main's
changes to the helm and the desktop's session list touch nothing this stack changes, and were tested when #5437 landed.
No golden scene shows a direct agent. Hosted CI runs only on demand and was not run.
