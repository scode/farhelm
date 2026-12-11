### Since the last review

The first delivery of this plan did not land. The landing monitor's spec-compliance review found an accepted gap in the
detail of the new rule R-0STE1. After reconnecting to a long-running session whose turns have all aged out of the
transcript Farhelm keeps, the `Agent ready` row comes back. That made the rule's summary, which says the cue clears once
the first turn begins, untrue in that case. The history entry had called this "no change of the approved meaning". The
monitor blocked the plan and then answered the block on your behalf with option A: accept the gap, point at it from the
summary, and add no protocol flag for it. It recorded that call in TODO.md's "Plan decisions to revisit".

This round changes only spec, history, manifest and changelog text. No code changed, and the three PRs were rebased onto
a main that had gained only plan bookkeeping and that TODO entry:

- [#5285](https://github.com/scode/farhelm/pull/5285/changes) changed: R-MG4R6, the protocol's rule for the stream of
  events the supervisor sends each viewer of a direct-agent session, now says in its summary that the stream carries the
  phase of the agent's protocol session (starting, ready, failed or lost) and each change of it, which only its detail
  described.
- [#5286](https://github.com/scode/farhelm/pull/5286/changes): rebased only.
- [#5287](https://github.com/scode/farhelm/pull/5287/changes) changed:
  - R-0STE1's summary now points at both cases where the cue shows again: after a `/clear`, and the accepted gap after a
    reconnect.
  - The history entry for that gap now says it changes the approved meaning and that the landing monitor accepted it on
    your behalf on 2026-12-11, as a decision to revisit.
  - R-0HQSX's detail had added duties to the failure line: say which of the three cases happened, without blame and
    without promising a way back. Those duties moved into the desktop app's own direct-agent rules (R-F20D9, summary and
    detail), and R-0HQSX now only points there.
  - R-1S9PD's summary now says a pane whose agent ended, failed or lost its connection refuses a dropped file before
    uploading it, in the closed line's words, as its detail already did.
  - The reviews after those edits asked for more of the same kind, all text and all describing code as it already was.
    R-F20D9's summary and detail now spell out when the header reads `● ready` and when the `Agent ready` row shows (the
    row also needs a live connection, a running agent and no prompt waiting or on its way), and the header's order
    (`connecting…`, then `ended`, then the startup phase, then a ready agent's turn state). The supervisor's R-ZE9PQ and
    the protocol's R-6A50T summaries now state the order of events around the move to ready. R-1S9PD's detail had said
    every file past the 32-attachment limit is refused before it uploads; the check is once per drop, so a drop that
    crosses the limit uploads files that then get no chip, and the text now says so. It also records a known gap, below.
  - The desktop module's summaries are now about 3 KB against a 2.5 KB cap, and its internals summary about 3.8 KB
    against 3 KB. The module records allowances for both, since shortening them would drop obligations.
  - The ACP changelog fragment gained the reconnect caveat, and its ready-cue sentence now gives the header and the row
    their own conditions.

The rest of this report is the first delivery's, updated where this round changed something.

### What this was about

An Antigravity (ACP) session gave no clear sign that the agent had started. Before the first prompt the surface showed
only dim lines from before the agent ran: the experimental notice, shell startup noise such as
`bash: no job control in this shell`, checkout progress, and `unhandled usage_update`. Nothing changed visibly when the
agent became ready. A prompt typed during startup went off before the agent could take it. A session whose agent could
not be set up, or whose connection to Farhelm was lost, still offered an editor whose prompts went nowhere.

At planning you chose the shape (option A): a turn header that moves from `connecting…` to `◐ starting…` to `● ready`, a
prompt marker that turns from dim to the prompt color once the agent is ready, and a one-line `Agent ready` cue that
stands until the first turn starts. You also decided:

- the startup output (shell stderr, checkout progress) stays visible while starting and when setup fails, and hides once
  the agent is ready, with no string filtering and no drawer;
- `usage_update` is ignored quietly;
- prompts typed while starting queue in the app, can be dropped with Esc, and go in order once the agent is ready;
- a failed agent gets a calm line in place of the editor.

You approved a new product rule for the startup phases (R-0STE1) and new wording for R-ATSYP (the prompt queue), R-0HQSX
(what stays after the agent ends), and R-20EX4 and R-P0G71 (checkout output for a directly integrated agent).

The stack has three PRs:

- The supervisor now tells the desktop app which phase the agent is in: starting, ready, setup failed, or connection
  lost. This is a new required field in the catch-up the app gets on attach, plus a live change event. It bumps the
  protocol version to 99. Saved checkpoints do not change.
- `usage_update` messages are consumed quietly. The "unhandled update" notice for genuinely unknown updates no longer
  shows a doubled dot.
- The desktop app follows the phase as decided above. The PR also carries the product-rule edits, four docs pages, and
  the TODO entry's removal.

### Things you should know

- **What the user sees now.**
  - While the agent starts, the header reads `◐ starting…` (amber), the prompt marker is dim, and the startup output
    shows.
  - Prompts typed then show `◌ queued`; Esc in an empty editor drops the last one.
  - Built-in commands such as `/clear` are refused with a note ("still starting") and stay in the editor, because they
    act on a conversation the agent has not opened yet. The agent's own slash commands queue like prompts.
  - Once ready, the marker takes the prompt color, the startup output hides, and the queued prompts go in order. If no
    turn has started, the header reads `● ready` (green), and while no prompt is waiting or on its way either, an
    `Agent ready` row shows below the transcript. A launch prompt's turn that is already running shows instead of both.
  - If setup fails or the connection is lost, the editor is replaced by a status line. Any prompts still waiting are
    dropped, and a note names the first of them. Focus moves to the transcript, which stays scrollable.
- **The display texts differ from the plan's.** Since the plan was written, `/clear` landed: it opens a new conversation
  in the running agent. Opening that new conversation can fail, and the app then shows a failed setup, so "could not
  start" would be untrue there. Separately, "lost" means the agent's connection to Farhelm ended while the agent still
  ran: the session itself is not lost, and an agent that hangs with its connection open stays ready, so neither "session
  lost" nor "stopped responding" was true. So:
  - `✕ startup failed` became `✕ setup failed`, and the line "The agent could not start. Its transcript stays here."
    became "The agent could not be set up to take prompts. Its transcript stays here."
  - `✕ session lost` became `✕ agent connection lost`, and the line "The agent stopped responding. Its transcript stays
    here." became "Farhelm lost its connection to the agent. Its transcript stays here."

  The words "failed to start" in your approved summary of the new rule are kept as written. Its detail says a failed
  `/clear` reads the same way. Spec review judged this a wording refinement that needs no approval.
- **R-ATSYP merges two approved texts.** After this plan was approved, the plan that lets Antigravity (ACP) take prompts
  while it works (`antigravity-acp-mid-turn-prompts`) landed and gave R-ATSYP an exception for agents that take a prompt
  mid-turn. The rule now carries both changes in one summary: prompts typed while the agent starts or works queue until
  it is ready or the turn ends, except that an agent that takes prompts mid-turn gets each one at once. Spec review
  judged both approvals to cover it.
- **For Antigravity (ACP), startup prompts can end the launch prompt's turn.** If the session was started with a launch
  prompt (the initial prompt given when the session is created), that prompt's turn begins as the agent becomes ready.
  Antigravity takes prompts mid-turn, so the prompts you typed while it started go at once, and the first of them ends
  that open turn, as any mid-turn prompt does: the turn ends as finished, nothing is cancelled, and commands the agent
  started keep running into the new turn. For an agent that takes prompts only between turns, they wait for the launch
  turn to end.
- **A Restart bug got fixed on the way.** Before, after Restart of an agent that had exited or been stopped, the desktop
  app read the earlier run's exit from the carried transcript. The restarted agent looked ended and took no prompts. The
  app now starts a new run at the Restart line. It drops nothing from the transcript, but no exit, running turn or turn
  count carries over the line. The earlier run's checkout output stays hidden, so a Restart that is starting or fails
  shows only its own. The review queue already held this bug. Its item is narrowed to what remains in the supervisor:
  the carried events themselves, and tool calls an interrupted run left open, which still draw as running above the
  line.
- **The supervisor's readying step changed order.** The step that makes the agent ready can send the launch prompt and
  prompts the supervisor accepted before the agent could take them. The move to ready is now announced after those
  prompts and their turn starts, not before. This is how the app knows a turn is running when it reads ready, so it does
  not send queued prompts that would only wait behind that turn. When the agent continues a saved conversation, the
  supervisor now also keeps the current run's checkout output while the agent replays its history.
- **Accepted gaps, stated in the specs:**
  - The `Agent ready` row comes back in two cases where there is no new start: after reconnecting to a session whose
    turns have all aged out of the transcript Farhelm keeps, and after `/clear`. After `/clear` this is right, since the
    new conversation has no turn yet. The reconnect case goes against your approved summary, and the landing monitor
    accepted it on your behalf (see "Since the last review"). Closing it would need a new protocol field.
  - Keeping a reader's scroll position steady when the startup output hides above them is exact in the common cases. It
    falls back to the old behavior (the view may shift) after a reconnect while the agent starts, and when a tool's
    output changes height in the same moment.
  - If a prompt queued during startup has exactly the launch prompt's text, the app can mistake the launch prompt for
    it. It then lets your own queued prompts go to the supervisor early, where Esc can no longer take them back. They
    are still delivered once and in order. Telling them apart would need the supervisor's queue at the moment the agent
    is ready, which the protocol does not carry.
- **An attachment refusal can go unseen (older than this plan).** The prompt editor has one note line. While it shows a
  note about a prompt that was handed back or dropped, a refusal note cannot show. For a pane whose agent failed this
  costs nothing, since the line in place of the editor already says the same. For the 32-attachment limit it can: a drop
  that crosses the limit uploads the extra files, which get no chip, and with that note line taken nothing says so. This
  goes against the attachments rule that upload failures are visible and nothing disappears silently (R-EDBS2). The
  desktop module's spec now records it as a known gap. It needs a reconnect that hands a prompt back, then a drop of
  more files than the draft has room for.
- **The startup rule's detail and a launch prompt.** R-0STE1's approved detail says that on the move to ready the header
  turns green and an `Agent ready` row appears, "which goes once the first prompt or turn begins". When the session has
  a launch prompt, its turn begins before the agent reads ready, so neither shows: the header goes from `◐ starting…` to
  the turn. The spec-compliance review judged this compliant, since the cue marks the stretch between ready and the
  first turn and here that stretch is empty. The code review read the sentence as a promise that both appear. I left
  your approved text as it is; the desktop module's detail states the launch-prompt case.
- **Startup model and effort refusals keep the agent ready.** If the agent refuses the requested model or effort during
  setup, the session still reads ready, as before: the agent takes prompts, and the refusal shows as a warning.
- **Older apps and supervisors.** This is a protocol bump (to 99), handled like every other: a desktop app and a
  supervisor need to be on the same side of it for direct-agent sessions. Antigravity (ACP) has not shipped in a
  release.
- **Docs pages changed:** Work in a session, Start a session, Keyboard shortcuts, and Antigravity.
- **The plan's spec section has one stale line.** One "must honor" line says a connection lost after the agent was ready
  maps to setup failed. The plan's acceptance criteria and its own rule edits say connection lost, which is what was
  built. Nothing to do.

### Open questions and possible follow-ups

- **Closing the reconnect gap.** If you reverse the landing monitor's call, the fix is a "this run has had a turn" flag
  in the catch-up the desktop app gets on reconnect, which needs another protocol bump, a supervisor change, a desktop
  change and tests. I would leave it as is: the case needs a long-running session reopened after its turns aged out, and
  the effect is one extra line while the agent still takes prompts.

- **Showing attachment refusals beside an unsent-prompt note.** The fix for the gap above is to draw both notes. I
  recommend a small follow-up, with a test that drops more files than fit while a handed-back prompt's note shows.
- **Optional wording for R-0STE1.** If you want its detail to read true literally for a launch prompt, add after the
  sentence about the move to ready: "When a launch prompt's turn has already begun by then, the header shows that turn
  and no row appears." No behavior would change.

- **A `session/new` reply without a conversation id.** If an agent answered the request that opens a conversation
  without giving it an id, the supervisor would still mark it ready, though later steps need that id. This predates the
  plan, and no agent is known to do it. I recommend a low-priority follow-up to treat it as a failed setup.
- **The supervisor half of the Restart bug** stays in the review queue
  (`review_feedback_queue/trailing-direct-agent-restart-carries-earlier-run-state.md`). I recommend triaging it with the
  other direct-agent items. It matters most for the tool calls an interrupted run left open.
- **The agent-instructions check reports errors on main.** `scripts/check-agents-md.py` reports eight errors and a
  warning on main before this plan. They come from review queue items and the triage archive citing bold labels as if
  they were headings. This stack does not touch those files. I recommend a small cleanup PR.

### PRs

- [#5285](https://github.com/scode/farhelm/pull/5285/changes): feat: report a direct agent's startup phase to viewers
- [#5286](https://github.com/scode/farhelm/pull/5286/changes): fix: stop showing acp usage reports as unhandled updates
- [#5287](https://github.com/scode/farhelm/pull/5287/changes): feat: show when a direct agent is starting, ready or
  failed

### Checks run, reused and skipped

This round, on the text it changed: `dprint` on the changed spec files, clean; `scripts/spec-for check`, no errors (its
383 warnings are the same as on main); `releasing/check-changelog.py format`, passed. No runtime tests ran this round,
since no code changed.

These ran on the final code; every push after them changed only spec, history, manifest and changelog text:

- Desktop direct-agent tests (`cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`): 134 of 134 passed,
  run ae19ecc8-41b2-4f71-ad33-13308d14653c.
- Supervisor direct-agent tests (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/)'`): 103 of
  103 passed, run 28cf119f-81ed-4437-81c9-c28d8c5a1f64.
- End-to-end direct-agent tests (`cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/)'`): 19 of 19
  passed, run b867bd80-bde7-49f4-a362-415a06353fd2. The zsh variant reports itself skipped because zsh is not installed
  where the tests ran, so login-zsh startup is not covered.
- Clean: `cargo fmt --check`, `cargo clippy -p farhelm-gui -p farhelm-supervisor --all-targets -- -D warnings`, the
  test-sleep check, `dprint check` on the changed spec files.
- `scripts/spec-for check`: no errors.

Reused, each from code unchanged since:

- Protocol tests, all of them, with the supervisor's direct-agent tests
  (`cargo nextest run -p farhelm-supervisor -p farhelm-proto --lib -E 'test(/direct_agent/) | package(farhelm-proto)'`):
  473 passed on the first PR's final code, run ecca1f15-0dc7-40c3-9ee6-ecf0e1b3e7d6. The protocol direct-agent tests
  again in the third PR's first round (`cargo nextest run -p farhelm-proto --lib -E 'test(/direct_agent::/)'`): 17
  passed, run 907e9380-d3bf-4ed7-b224-ab54a44f3358. The protocol code has not changed since; only its spec text has.
- Helm client tests (`cargo nextest run -p farhelm-helm-client`): 99 passed, run 1fb3ddf7-2933-418c-9f7c-d641a7f3871d.
  Untouched since the first PR.
- Checkpoint view tests (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/direct_agent::checkpoint::/)'`): 10
  passed, run e47c3dcb-4ba2-4673-ac30-78f535bfd8cb. The first PR added the phase to their hand-kept view files; the
  saved checkpoints themselves are unchanged.
- ACP driver tests (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/direct_agent::acp::/)'`): 47 passed, run
  d5765db2-8fff-4a54-bc7b-a225ce66dda4. Run on the second PR, and the later supervisor runs above include them.
- Website build with its link check: passed in the third PR's second round. The docs pages have not changed since.
- `scripts/check-agents-md.py`: run after the review queue item was renamed to cover only the supervisor half of the
  Restart bug. It reports only the errors already on main (see follow-ups).

Same-session failures I kept (not flakes):

- 0d054474-ad2e-4bc9-8902-596a3130a100, 85568d29-3cc4-49f6-93b7-d88ffdf94f64 and b10fc5ed-0f99-4d55-9012-8dfe0aed212d
  (`cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^terminal::set::tests::.*direct_agent/)'`):
  new desktop tests failing while they were being written. All pass now.
- e7d37290-fad2-4666-8209-25410db16a47, 77a57b48-d5c8-44cf-944d-d14baec6efad, 762dc7c2-77cd-4897-9d10-1fa40bd04e85,
  f206a5d4-cceb-42cf-9391-f0a844ea9ddc and da2368c0-14f3-4d25-bb0c-09645b068545
  (`cargo nextest run -p farhelm-gui --lib -E 'test(/<the new tests' names>/)'`), and
  dcc4ed43-4c96-4592-8dd2-0ae4afde6698 and 76f55865-515a-4490-958f-cd1411a828c4 (the same with `-p farhelm-supervisor`):
  deliberate runs of the new tests against the old behavior. They show the new tests fail without the fixes.

Skipped:

- The full test battery: the change is confined to the direct-agent path, which the runs above cover end to end.
- The desktop screenshot goldens: no golden scene shows the direct-agent surface.
- Trying it in the desktop app: the run is unattended.
- The real-agent drift tests: they are opt-in and spend vendor turns.

### Review gate

GPT-6.2 Sol at high effort reviewed each PR for correctness, design and idiom.

- **First PR, one round.**
  - Fixed:
    - the supervisor rule's wording, so that "ready" means setup has finished and a viewer detached by a step reads the
      phase from its next catch-up;
    - a test that rebuilt the attach path by hand instead of driving the real one;
    - a checkpoint test fixture.
  - Declined for this plan (both described above, one with a recommended follow-up):
    - the reply without a conversation id;
    - refused model or effort keeping the agent ready.
- **Second PR, one round.** One test improvement, made.
- **Third PR, five rounds.**
  - Round 1 found the Restart bug above, and these, all fixed:
    - a prompt put back into an editor the pane no longer draws;
    - focus landing on the wrong element in a closed pane;
    - the ready cue missing after the agent replayed a saved conversation;
    - that replay dropping the current run's checkout output;
    - scroll jumps when startup output hid;
    - a docs sentence.
  - Rounds 2 to 4 found smaller cases of the same kinds: the scroll-position bookkeeping, startup output written during
    a replay, the race between ready and the launch prompt's turn, prompts held after a failure, a replayed prompt
    mistaken for a held one, uploads into a closed pane, and a stale "still starting" note. Each was fixed, or stated as
    one of the accepted gaps above.
  - After the third round of fixes to the scroll-position tracking, I reassessed it as the plan requires for repeated
    repairs of one component. I stopped there and kept its fallback for the remaining cases.
  - Round 5 found the same-text launch prompt (accepted, above), and the stale note and editor hints after a failed
    setup (fixed). It also found the hidden upload refusal (left, above).

Spec-compliance reviews ran on each PR that edits specs. Their findings were wording, missing pointers, manifest entries
and history lines, all fixed. The whole stack was then reviewed in two parts. Round one found one wrong reason in the
new rule's detail, which said `/clear` sets up a new protocol session; it opens a fresh conversation in the same one.
Round two was clean, and judged the merged R-ATSYP summary and the changed display texts to be covered by your planning
approvals. The landing monitor's own review then found the reconnect gap and the three wording fixes described in "Since
the last review", and blocked the plan.

This round, the code reviewer (GPT-6.2 Sol, high effort) read the text changes six times, each against the code. Every
round found summaries or details that said less or more than the code does. Those are the clarifications listed in
"Since the last review", and the last round found only one clause missing from a summary, which was added. Two of its
points are not acted on, both stated above: the R-0STE1 launch-prompt wording, which the spec review judged compliant,
and the code side of the attachment-note gap, which predates this plan and is a recommended follow-up.

The spec-compliance review of the whole stack ran in two parts and was clean at the end. The part covering the protocol
and supervisor rules was clean after one fix (the readying order in R-ZE9PQ and R-6A50T). The part covering the desktop
app and the product rules re-checked each fix round and ended clean. Its only open item is record only: the
attachment-note gap, which it asked to be named against R-EDBS2 (done) and brought to you (above).

### Landing

#### What landed with it

This was the only plan in the round. Main gained nothing since the stack's base except plan bookkeeping and the TODO
entry recording the decision on the reconnect gap, so nothing on main could interact with it, and the stack landed
without a rebase.

#### The earlier landing block

The previous landing round blocked this plan: R-0STE1's detail carried an accepted gap that the approved summary did not
allow. After reconnecting to a long-running session whose turns have all aged out of the transcript Farhelm keeps, the
`Agent ready` cue shows again. The landing monitor answered the block on your behalf: it accepted the gap, had the
summary point at it and asked for three wording fixes. That decision is in TODO.md's "Plan decisions to revisit". This
delivery made exactly those edits, and the reviews below confirmed that.

#### Fixes made at landing

All rule text, the manifest, one docs sentence and two code comments, from the spec-compliance review. None changes what
an approved product rule means:

- R-0STE1's detail had said the header turns green and the `Agent ready` row appears at every move to ready. When the
  session's launch prompt has already started a turn by then, the header shows that turn and no row appears, as the
  code, the desktop app's own rule and the approved acceptance criteria all say. The detail now says so. The summary,
  under which the cue clears once the first turn begins, already covered this case.
- The desktop app's rule R-F20D9 now ties `● ready` to the conversation on screen having had no turn, with `/clear` and
  a reattach pointed at its detail. It had said the run, which after a `/clear` has had turns. R-Q76YA's summary now
  says its detail holds two accepted gaps, as the history records, not one.
- The desktop direct-agent module now declares that it implements the Restart part, since the surface reads the Restart
  separator and hides an earlier run's startup notices.
- Two new comments in the desktop transcript code restated the supervisor's rule for dropping held prompts. They now
  cite it (R-D4659).
- The docs page on working in a session said an earlier run's notices "stay hidden" after a Restart. That was untrue
  when the earlier run had failed, since its notices were showing. The page now says they are hidden.

#### Review

Two spec-compliance reviewers each checked the stack against one part of the routed rules. Neither found a violation or
anything that needs you. Both asked for the fixes above, and the reviewer covering the desktop app's rules then checked
those fixes and found them clean. The product-rule edits (R-0STE1, R-ATSYP, R-0HQSX, R-20EX4, R-P0G71) match the
approved wording plus the edits the block's answer directed.

#### Possible follow-ups

- The attachment limit has a gap against the promise that upload failures are visible and no attachment disappears
  silently (R-EDBS2). This gap predates the plan, and the report describes it. The reviewer noted that this delivery
  rewrote the desktop app's attachment rule (R-1S9PD) to say what the code does and recorded the gap without a decision.
  Either the code could keep the promise (refuse or trim at the limit, and show both notes), or the promise could accept
  the gap. That choice is yours.
- The reviewers found the goal file's spec section asking for a failure after the agent was ready to read as setup
  failed, where its acceptance criteria and the approved rule say lost connection. The code follows the criteria and the
  approved rule, so nothing needs changing.

The report's open questions and follow-ups stand.

#### Checks

The plan's code is exactly what the previous landing round tested when it blocked the plan. This delivery changed only
rule text, history, the manifest and the changelog fragment, and the fixes made at landing change only rule text, the
manifest, one docs sentence and two code comments. Main after the merge is the tested tree plus plan bookkeeping. So the
builds and test runs of that round still cover the code, and this round reran only the checks that read the changed
text.

Reused from the previous landing round, at the same code, on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu
machine:

- the workspace tests through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop`, with
  `CARGO_BUILD_JOBS=4`): run d6a5dc86, 9780 passed, 167 skipped; one runtime skip, the check that an agent's protocol
  survives a login zsh (the worker has no zsh; the stack does not change that launch path);
- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`: only the unused `save_ntfy_config` warning in the
  helm that main already has;
- the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`): passed. This round's
  one-word change to a docs paragraph cannot affect the build.

Reused from the previous landing round, locally: `cargo fmt --all -- --check` and the test-sleep check
(`python -B scripts/check-test-sleeps.py`). This round's comment edits were checked with `rustfmt --check` on the file.

Run now, locally, at the final tree: `python3 -B scripts/spec-for check` (0 errors), `dprint check` on every Markdown,
MDX, JSON and TOML file the change touches (the changelog fragments are excluded from dprint), and
`python3 releasing/check-changelog.py format`: passed. `python3 scripts/check-agents-md.py` reports the same errors main
already has.

Skipped: the GPUI screenshot goldens and the GUI smoke, since no golden scene or smoke step shows the direct-agent
surface; the doctests, since no documented example changed; the desktop app crate's own tests and lints, since nothing
in `crates/farhelm-desktop` changed.
