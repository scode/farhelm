### What this was about

In an Antigravity (ACP) session, a prompt typed while the agent's turn was still open sat `◌ queued` until the turn
ended. Antigravity keeps a turn open until every command it started in the background has exited, so a turn that started
a dev server or a watcher never ended as far as Farhelm could tell. The next prompt never went out, and Escape could
only drop it. A prompt another agent delivered waited in the supervisor's queue the same way.

At planning you decided that Antigravity (ACP) takes a prompt mid-turn, as the Antigravity CLI itself does. That was
checked by hand against version 1.5.28: the new prompt ends the open turn as finished, and the commands the agent left
running carry on into the new turn. Every other ACP agent keeps queueing. Nothing goes mid-turn while a permission
request waits or after a cancel. The turn header and session status stay as they are, an accepted gap: while only a
background command holds the turn open, the header still shows the turn as working, the session shows Running, and no
turn-finished sound or alert fires. You approved the new Antigravity rule (R-7SXR6) and the new wording of the
prompt-queue rule (R-ATSYP) word for word.

The stack builds this in two PRs. In the first, the supervisor running the session sends such a prompt to the agent at
once. The session information it sends the desktop app also gains one optional field saying that this agent takes
prompts mid-turn. In the second, the desktop app reads that field and sends the prompt at once instead of holding it in
its own queue. It also updates the docs and removes the TODO entry.

### Things you should know

- **What the user sees now.** In an Antigravity (ACP) session, a prompt sent while the agent works shows `sending…` and
  goes at once. The turn it interrupts ends as finished, with no cancelled marks on its running commands, which finish
  later inside the new turn. Only one prompt is in flight at a time. A prompt sent before the previous one reached the
  agent waits `◌ queued`, and so does one sent while an approval request waits; each goes once the way is clear. Escape
  can no longer take back a prompt that already went.
- **Stricter than the plan in one corner.** An approval request can be pending with no turn open: a background command
  that finishes can wake the agent, and it may then ask for approval with no prompt of yours open. Read literally, the
  plan would still have sent a prompt typed then. The desktop app holds it until you answer, which matches your decision
  that prompts wait while a request is pending. (A wording question this raises is under follow-ups.)
- **Your approved texts gained pointers.** Spec review found that the summaries of R-7SXR6 and R-ATSYP promised the
  prompt goes at once without saying it waits while an approval request is pending. Both summaries now end that clause
  with "(exception in detail)". R-ATSYP's detail already sent readers to R-7SXR6 for which agents take a prompt
  mid-turn; it now sends them there for when such a prompt still waits, too. The meaning is unchanged, but the texts are
  no longer byte-for-byte what you approved. Their history entries record the additions.
- **A change when the agent ends.** This applies to every directly integrated (ACP) agent, which today means only
  Antigravity (ACP). If the agent exits while prompts wait in the supervisor's queue, those prompts are now dropped,
  each with a warning in the transcript. Before, the supervisor would "send" the oldest one to the agent that had just
  ended.
- **A new refusal.** Prompts to Antigravity no longer wait in the supervisor's bounded queue. So, for any directly
  integrated agent, the supervisor now refuses new input once its backlog of messages not yet written to the agent nears
  what a saved checkpoint may hold. A prompt typed in the desktop app then gets a warning in the session saying "the
  agent is not reading its input" and stays `sending…`; a delivering agent gets the same reason as an error. This only
  happens if the agent stops reading for a long time while you keep sending. The supervisor's checkpoint rule (R-PS4ZX)
  now states this limit. R-D4659, the rule for prompts other agents deliver, lists the refusal.
- **Two races accepted rather than engineered away.** The supervisor's rule for prompts during a turn (R-S4ME6) names
  both:
  - The agent can ask an approval question in the moment before a prompt the supervisor already took reaches it. The
    question then stays shown until answered.
  - If the agent gives the old turn a late answer, such as an error, after the new prompt was taken, that answer is
    ignored, as for every mid-turn ending.
- **Cancel still ends carried commands.** Cancelling the turn stops the background commands too, as Antigravity itself
  does. A command that outlives the turn it started in shows as cancelled when the turn it was carried into is cancelled
  or the agent ends.
- **Older sessions keep queueing.** The new field is optional and older desktop apps ignore it, so there was no protocol
  bump. A session started by a development build from before this change keeps the old queueing until its next start or
  Restart. Antigravity (ACP) has not shipped in a release, so no released session is affected.
- **Rebase onto main.** Two other ACP plans landed while this ran: tunnel links in the transcript and the launcher's
  experimental badges. Neither touches prompt sending. The only effect was that the desktop direct-agent module's
  internal spec file went 731 bytes over its 20 KB size budget. The stack records a size allowance for it with the
  reason, which is the repository's normal way to accept that. No follow-up is needed unless you would rather split the
  file.
- **Docs pages changed:** Work in a session ("Send prompts"), Keyboard shortcuts (the Enter row), and Antigravity (a new
  first gotcha for Antigravity (ACP)).

### Open questions and possible follow-ups

- **R-7SXR6's wording in one corner.** R-7SXR6 says a prompt sent while an approval request is pending "waits as for any
  agent". With a request pending but no turn open (the corner above), a prompt to an agent that does not take prompts
  mid-turn would go at once, so "as for any agent" is slightly loose there. Options:
  - Reword it, for example to "waits until the request is answered". This would be a change to a rule you approved.
  - Leave it as it is. The behavior is right, and the corner is rare.

  I recommend leaving it unless you are touching that rule anyway.
- **A follow-up can overtake a lost prompt after a reconnect.** Say the connection drops with prompt A in flight and B
  queued, and A never reached the supervisor. The desktop app puts A back in the editor but sends B straight away. This
  is already in the review queue for the idle case
  (`review_feedback_queue/trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md`). For Antigravity (ACP)
  it now also happens while a turn is open, without waiting for the turn to end. The fix queued there covers both cases:
  pause the queue while a predecessor's fate is unknown. I recommend fixing it through that review item. The item also
  quotes R-ATSYP's old summary, so whoever fixes it should read the new one.
- **Escape in a brief window.** There is a short gap between the moment the supervisor relays a prompt and the moment
  its turn's start reaches the desktop app. In that gap, Escape or Ctrl+C in an empty editor finds no running turn and
  does nothing; a second press works. This window exists for every agent today, after any queued prompt goes, but it now
  opens more often for Antigravity (ACP). One possible fix is to let cancel treat a prompt whose turn has not started
  yet as a running turn. I recommend a small follow-up for it, at low priority.
- **The supervisor's automatic replies are still uncapped.** The new refusal covers prompts and other input you send.
  The supervisor also writes replies of its own to requests the agent makes, such as its answers to the agent's protocol
  calls. Those are still not capped while the agent is not reading, as before this change. It could only matter for an
  agent that stops reading its input but keeps sending requests for a long time. Then a saved checkpoint could grow past
  what a later supervisor can read. After a supervisor restart, that session would show as Unknown, with the agent left
  running untouched and its transcript not shown. I recommend a low-priority follow-up to cap those replies too.
- **The pending plan acp-agent-ready-cue must keep this exception.** That plan gives ACP sessions a clear signal when
  the agent becomes ready after starting. It carries an approved rewrite of R-ATSYP based on the old text; run as
  written, it would drop this plan's mid-turn exception. Nothing on that plan records this yet, and executors cannot
  edit plan files. I recommend adding a Decision to it that its R-ATSYP rewrite keeps the mid-turn exception.
- **acp-slash-commands, now in flight, touches the same session start.** Its `/clear` opens a new conversation in the
  same session. Whichever of the two plans lands second must make sure a session after `/clear` still tells the desktop
  app that Antigravity (ACP) takes prompts mid-turn; otherwise prompts there would queue again until the next Restart.
  The landing monitor's careful rebase is where this gets checked. Nothing is needed from you unless that landing
  reports a problem.
- **A broken citation on main.** The plan file of `acp-slash-commands`, which is on main, cites a rule R-QHC43 that does
  not exist. Every run of the repository's spec check reports it as three errors, for every change, until it is fixed.
  That plan is being executed now, and only a planning PR may edit a plan file. I recommend correcting the citation in a
  planning PR once that plan is no longer in flight.
- **Two older wordings review noticed (optional):**
  - The rule for how prompts the supervisor holds appear when the desktop app reconnects (R-6A50T) describes them as
    waiting "until the agent is free". That no longer covers every reason the supervisor holds one.
  - `farhelm agent prompt` lets one agent send a prompt into another running session. It is turned off for now, and the
    rule that turns it off (R-JWP00) still describes it as reaching a "Claude or Codex" session, though it would also
    reach agents like Antigravity (ACP).

  Both predate this plan. I recommend leaving them until those rules are next edited.

### PRs

- [#5283](https://github.com/scode/farhelm/pull/5283/changes): feat: send prompts to antigravity (acp) while a turn is
  open
- [#5284](https://github.com/scode/farhelm/pull/5284/changes): feat: send desktop prompts to antigravity (acp) mid-turn

### Checks run, reused and skipped

Run on the rebased stack (the spec-text fixes that review asked for afterwards changed no code):

- Desktop direct-agent tests (`cargo nextest run -p farhelm-gui -E 'test(/^direct_agent::/)'`): 81 of 81 passed, run
  80011942-ed40-4613-9cfd-da70a6ff59c8. Main's tunnel-link work changed this module, so I ran them again.
- `cargo fmt --check`, `cargo clippy -p farhelm-gui --all-targets`, the test-sleep check, `dprint check`,
  `releasing/check-changelog.py format`, and the website build with its link check: all clean.
- `scripts/spec-for check`: no errors from this stack; only the broken citation on main noted above.

Reused from before the rebase. The 121-test run, the end-to-end run and clippy ran on the first PR's final supervisor
code. After them only tests and spec text changed in that PR, and the changed tests were run again (below). Main changed
nothing in the supervisor, protocol, fixture or end-to-end test crates since:

- Supervisor and protocol direct-agent tests with the fake agent's tests: 121 of 121 passed, run
  06d0c6b4-006f-4e44-9f95-6c8f9b4fea0c.
- The tests added after that run were run again:
  - ACP driver tests: 31 of 31 passed, run e60d1f7a-2261-4ff4-b480-51a480163a72.
  - Fake agent tests: 7 of 7 passed, run b2b40950-19d0-4f79-ba7c-710ddac8cee9.
- End-to-end direct-agent tests: 17 of 17 passed, run 56966626-6dc1-4936-802d-1c4b1d24ab88. The zsh variant reports
  itself skipped because zsh is not installed where the tests ran, as before this plan.
- Clippy on the supervisor, protocol, fixtures and `farhelm` crates (all targets): clean on the first PR.

Same-session failures I kept, while writing tests that later passed (not flakes):

- 785d50e7-57e8-4bfb-8a1e-ff6dd488a93e: expected failures of the old queue-behind-turn tests.
- d14df77c-612a-4668-8ef1-407d8c9279d8: the new end-to-end test read the new field from a snapshot that predates the
  session opening.
- 08a99e6c-4f60-4fd2-a23f-9dd3c5b5f81c: a desktop test's helper drains what it reads.

Skipped:

- The full test battery: the changes are confined to the direct-agent path, which the runs above cover.
- Trying it in the desktop app: the run is unattended.
- The real-agent drift tests: they are opt-in and spend vendor turns.

### Review gate

GPT-6.2 Sol at high effort reviewed each PR in two rounds. It reviewed for correctness, design and idiom, and checked
the tests against the repository's test-authoring checklist.

- **First PR.** Round one found:
  - the first approval-question race above, declined and documented;
  - an unbounded count of unwritten messages, fixed by the new refusal;
  - two tests that relied on timers. They now hold the fake agent until the test itself lets it go, so their outcome no
    longer depends on timing.

  Round two found:
  - the uncapped automatic replies, declined as above;
  - the late answer to a superseded turn, declined as above;
  - one more timer-based test, fixed the same way.
- **Second PR.** Round one found:
  - the reconnect overtaking, declined as above;
  - an approval request with no turn open that did not hold the prompt, fixed;
  - a test that played events in an order the supervisor never sends, fixed;
  - docs overstatements, fixed;
  - desktop rule wording, fixed.

  Round two found:
  - the Escape window, declined as above;
  - two docs sentences that still overstated delivery, fixed.

Spec-compliance reviews ran on each PR until clean or only notes needing no change remained. They ran again on the whole
stack after the rebase, in two parts, for three rounds:

- **Round one** found three things, all fixed:
  - no rule stated the new refusal;
  - R-7SXR6's summary did not point at its exception;
  - R-ATSYP's detail carried a clause beyond what you approved. That clause now lives only in the desktop app's own
    rules.
- **Round two** asked for the same pointer on R-ATSYP and a summary clause for the refusal, both added.
- **Round three** was clean; its notes needed no change, and those worth your attention are above. Nothing needed your
  approval.

### Landing

#### What landed with it

This was the only plan in the round. Since its PRs were based, main gained the `acp-slash-commands` plan: the
slash-command menu, `/clear` opening a fresh conversation on the running agent, and `/model` and `/effort`. Both plans
changed the same parts of the supervisor's ACP driver, its adapter, its tests, the end-to-end suite and the rule text,
so the rebase conflicted in both PRs. Every conflict was additive, and I resolved each by keeping both sides. Where the
two plans had each added a test helper under the same name, I renamed main's. Neither plan bumped the protocol again
(main's is 98), and neither changed a saved-state format the other relies on.

I checked the interactions that produce no conflict on purpose, and a fresh-context cross-plan review did the same
independently. Both found them sound:

- A prompt sent while `/clear` opens the new conversation still waits, also for an agent that takes prompts mid-turn,
  and goes once the clear has applied Guarded and the carried model and effort.
- The session's "takes a prompt mid-turn" flag survives `/clear`, which resets only the advertised commands and mode.
- `/clear` is still refused while a turn runs, and a turn ended by a mid-turn prompt cannot keep it refused.
- Agent commands picked from the slash menu are sent as prompts, so they now go at once mid-turn like typed ones.

A new driver test pins the first two.

#### Fixes made at landing

- A desktop-app test fixture that came with `acp-slash-commands` listed every field of the session metadata and so did
  not compile once this plan added the mid-turn flag. The rebase reported no conflict there because the two sides
  touched different lines. The fixture now leaves the flag at its default, which is what those tests were written for.
- Rule text only, from the spec-compliance review and the cross-plan review: the plan's rewritten lists of when a prompt
  waits (R-D4659's summary and detail, R-S4ME6's detail and R-E4NJS's detail) now name a clear in progress (R-BWGME),
  and R-S4ME6 says the flag survives a clear and cites the new test. R-PS4ZX's reason for the 64-message headroom on
  unsent messages now covers every step that releases held prompts (a turn's end, an output gap or a finished clear as
  well as a permission answer), and so does the matching code comment. The bound itself was already enough. The
  supervisor contract's size notes now count sixteen rules.
- The docs page on working in a session lists a `/clear` in progress among the places a prompt waits on the agent's
  host, as its wording before this plan implied.

#### Review

Two spec-compliance reviewers, one per part of the routed rules, checked the rebased stack with what main gained in
view. Neither found a violation or anything that needs you. One asked for the rule-text fixes above; the other's outcome
was clean. The product rules this plan adds or changes, R-7SXR6 and R-ATSYP, match their approved wording except for an
added "(exception in detail)" pointer. That pointer keeps the meaning, and the history file records it.

#### Possible follow-ups

- `/clear` is refused while a turn runs, and an Antigravity turn stays open while a command it left running (a dev
  server, say) runs. So in such a session `/clear` works only after a cancel, which also stops the command. This was
  already true before this plan, and the plan does not make it worse. The plan's existing follow-up, showing such a turn
  as idle, would remove it. Until then, a sentence in the Antigravity docs' gotchas could say so.
- A later rewrite of the desktop app's queue rule (R-ATSYP), such as a planned agent-ready cue, must keep this plan's
  mid-turn exception.

The report's open questions and follow-ups stand.

#### Checks

The stack changes the supervisor's ACP driver and runtime, the protocol's session metadata, the fake ACP agent, the
end-to-end suite, the desktop app's prompt sending and the docs website. The rebase onto `acp-slash-commands` voided the
executor's runs, so the Rust checks ran again on the merged tree. Main after the merge is the tested tree plus plan
bookkeeping. The landing's last fixes, made after the Rust runs below, change only rule text, one docs paragraph, one
code comment and one test's doc comment.

Run now, on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- the workspace tests through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop`, with
  `CARGO_BUILD_JOBS=4`), after the test-fixture fix: run 9cfe32b3, 9744 passed, 167 skipped; one runtime skip, the check
  that an agent's protocol survives a login zsh (the worker has no zsh; the stack does not change that launch path). The
  run before the fix, 7672c46d, did not compile the desktop app's tests, which is how the fixture problem showed;
- `cargo clippy --all-targets`, after the fixture fix: only the unused `save_ntfy_config` warning in the helm that main
  already has;
- the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`), at the final tree:
  passed.

Run now, locally:

- the supervisor's direct-agent unit tests (`cargo test -p farhelm-supervisor --lib direct_agent::`) right after
  resolving the rebase, before the worker runs: passed, including the new clear test;
- `python3 -B scripts/spec-for check` at the final tree: 0 errors;
- `dprint check` on every Markdown, MDX, JSON and TOML file the change touches (the changelog fragments are excluded
  from dprint), `python3 releasing/check-changelog.py format`, `cargo fmt --all -- --check` and the test-sleep check
  (`python -B scripts/check-test-sleeps.py`): passed.

Skipped: the GPUI screenshot goldens and the GUI smoke, since the desktop change alters when a prompt is sent, not what
is drawn in any captured scene; the doctests, since no documented example changed; the desktop app crate's own tests and
lints, since nothing in `crates/farhelm-desktop` changed.
