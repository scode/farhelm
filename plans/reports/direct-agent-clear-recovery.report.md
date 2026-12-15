### What this was about

Ten triaged review findings about direct agent sessions (the Antigravity (ACP) agent type, which is not yet in a stable
release), mostly about `/clear` (starting a fresh conversation in the running agent) and how it recovers when something
goes wrong. You accepted all ten as code fixes on the 2026-12-12 triage page. Each became one draft PR in a single
stack:

1. A `/clear` the supervisor picked up again after a restart could give up its wait across a stretch of lost agent
   output even though the agent had provably never seen the request, so prompts held for the clear could go to the old
   conversation. It now keeps waiting when the agent host's positions prove the request was never written.
2. An agent reply over 4 MiB was dropped with a warning only. When that reply was the answer a `/clear` waited for, the
   session sat Idle with every prompt held and every later `/clear` refused, until Restart. A dropped reply now counts
   as lost output and runs the usual recovery.
3. Clicking a slash-menu row drawn before a reconnect could run the command (a `/clear` included) against the
   replacement connection the user had not seen yet. Such a click now does nothing.
4. After lost output swallowed the agent's answer to a `/model`, `/effort` or mode change, the change waited for good,
   and since a waiting change refuses `/clear`, every later `/clear` was refused until Restart. Lost output in a ready
   session now retires those changes with a warning that their outcome is unknown.
5. A status update computed before a `/clear` could be published after it, briefly undoing the new conversation's
   capture, so a Restart in that moment could resume the conversation the user had just cleared. Status is now published
   in order.
6. A saved session state whose parts contradict each other (for example a turn open while the session was still
   starting) was accepted on restore, and the agent's next reply could crash recovery in debug builds or replace the
   open turn. Such state is now refused like any other unreadable state. No Farhelm build writes it.
7. The editor's "not connected right now" refusal of `/clear` stayed on screen after the session went live. That was
   already fixed on main by #5360 before this plan ran, so this PR only adds a regression test.
8. An agent could answer a `/model` or `/effort` change (or a setting a `/clear` carries over) without an error but not
   make it, and the status line quietly showed the agent's own value. That now shows a warning naming the value the
   agent reports.
9. A `/clear` whose new conversation reported no settings warned that it "does not offer" an effort the agent had
   reported as current without listing it among its choices, and dropped it. It now carries that value over.
10. A mode whose ID marks it as Guarded's asking mode (`auto` or `default`) but whose name reads like a bypass mode was
    treated as both: the switch latched YOLO, and the same report let a Guarded `/clear` finish and send its held
    prompts into that mode. Such a mode now fails closed: Guarded never switches to it and does not accept it.

### Things you should know

- **The overlong-reply fix (2) is narrower than the plan worded it.** The plan said any overlong message dropped while
  the session waits on the agent should start the recovery Farhelm runs after lost output. Now every dropped message
  starts it except an ordinary update from the agent (part of its reply, or a tool call's output such as a whole-file
  diff of a file of a few MiB, the realistic overlong message). Answers to Farhelm's requests (a `/clear`, its setup
  steps, a `/model`, `/effort` or mode change) and the agent's own requests all recover. A dropped update still only
  shows the existing "message ignored" warning in the transcript, in place of that piece of output, and the session
  carries on. The reason: when the user restarts a session, the agent replays the whole conversation's updates,
  including the overlong one, so treating it as lost output would make every Restart of that conversation fail, and
  mid-turn it would cancel a permission request the user is about to answer. While the agent replays, the session cannot
  tell an awaited answer from the updates around it, so the only workable line is the message's own kind. A Guarded
  `/clear` cut short this way still fails rather than going ahead in a mode not confirmed to ask.
- **A setting change that lost output retires is counted as made when it would switch to a mode that does not ask (4).**
  The finding asked for retirement only. Retiring silently would leave an asking mode shown while the agent might run
  unrestricted, so a retired switch to such a mode is shown and fires the YOLO latch, with a second warning saying so.
  The cost: if the agent never actually made that switch, the session list shows the YOLO marker for the rest of the run
  anyway. This changed the wording of the YOLO marker's product rule and its hover text, so the marker no longer claims
  the agent reported the switch (searchable: R-X3YRS). The plan says an unlisted product-rule change that needs you
  blocks. The spec review judged this a wording alignment in the safer direction that does not need you, so it did not
  block.
- **Changelog notes:** the Antigravity (ACP) agent type shipped only in 0.47.0 release candidates, so these fixes amend
  unreleased work. Per the changelog rules each PR adds a curator paragraph to the existing `antigravity-acp.md`
  fragment instead of a fragment of its own.
- **A test-only deadlock was found and fixed in the status-ordering PR (5).** One supervisor unit test of the
  direct-agent runtime (`the_yolo_latch_survives_a_lost_connection_and_a_supervisor_restart_clears_it`) started hanging
  about once in 25 runs. The in-order status publishing made a test-only helper able to deadlock against it: the helper
  held a read of the published status while waiting for the session's state, which the publisher holds while sending.
  Every production reader of that status was checked, and none holds a read that way; the helper was fixed in the same
  PR. No flake was recorded, since the stack itself caused the hang and fixed it.
- **The setting-change warning (8) assumes the agent answers changes in the order they were sent.** With two changes of
  the same setting in flight, only the latest is judged; one answered out of order can warn about the newer value. An
  answer that lists the setting without saying its value shows the value asked for, and warns if the setting no longer
  offers it. Whether any real agent answers a refused setting this way rather than with an error is unverified. The
  whole-stack spec review found the product rules did not state any of this, so its PR now adds it, including the
  in-order assumption as an accepted gap, to the rule on applying a carried setting (searchable: R-A6JEC).
- **Fail closed has a cost (10).** The bypass check matches words in a mode's name ("yolo", "bypass", "skip",
  "dangerous"). A genuinely asking mode whose name happens to contain one of them would now make every Guarded launch of
  that agent fail, where before it only latched YOLO wrongly. No agent is known to list such a mode either way.

### Open questions and possible follow-ups

- **Setting warnings (8):** a refused setting change (an error reply) still names the setting by its raw ID ("thinking")
  and never says "the new conversation" during a `/clear`, while the new no-error warning says "effort". A small wording
  follow-up would make them match.
- **Setting warnings (8):** when a superseded change's answer lists the setting without a value and the newer change is
  then refused with an error, the status line shows the setting's first choice, which nobody picked. Rare; a follow-up
  could fill in the value for superseded answers too.
- **Setting warnings (8), pre-existing:** if any other field of a setting answer has the wrong type, the whole
  configuration in it is ignored and the requested value is shown unchecked. Reading only the configuration field would
  close that.
- **Guarded mode check (10):** an agent listing both `Auto` and a bypass-named `auto` (IDs differing only in case) would
  get a Guarded switch to `Auto` followed by a failure with a misleading error. It still fails closed.
- **Guarded mode check (10):** whether a mode report that differs from a listed bypass mode's ID only in letter case
  should latch YOLO was left as it was (it does not).
- **Saved state check (6):** two further refusals a reviewer suggested were left out because no older build could be
  shown never to write those states: setup steps queued with nothing pending, and a pending prompt not tied to the open
  turn. Neither can crash recovery.
- **Spec and docs wording, optional:** the product-level rule for `/model` and `/effort` could name the new warning (8)
  too, as the driver's rule now does (searchable: R-QHC43, R-A6JEC); the agents docs could mention lost output retiring
  setting changes, and the `/model` section of the session docs could mention the new warning; the Guarded rule puts the
  bypass exclusion inside the Antigravity example though it applies to any agent type (R-3CZP5).

### PRs

1. #5612 — keep an adopted `/clear` waiting when the agent never saw it
2. #5616 — treat an overlong agent reply as lost output
3. #5618 — ignore a slash-menu click drawn before a reconnect
4. #5626 — let `/clear` go ahead after lost output takes a setting answer
5. #5627 — keep a stale status from undoing a cleared conversation's capture
6. #5637 — refuse a saved agent state whose parts contradict each other
7. #5638 — test: cover a `/clear` refused before the first snapshot
8. #5641 — warn when the agent answers a setting change without making it
9. #5642 — carry a setting the agent reported without listing it
10. #5645 — never take a bypass-named mode as Guarded's asking mode

### Checks

Run at the stack tip's code (only spec text changed after these runs; recorder run IDs):

- `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent::)'`: 247 passed (6d6d4619).
- `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::) | test(session_list::)'`: 968 passed (0efbb189).
- `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agents::)'`: 83 passed (8d07652f).
- `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings` clean; `cargo fmt --check` clean; the test-sleep
  check passed (325 delays, 0 without a rationale); `releasing/check-changelog.py format` passed;
  `scripts/spec-for check` passed (0 errors).

Per PR, during the stack: the affected crate's direct-agent tests after every change, and deliberate breaks of each fix
to confirm its tests fail without it (every one did). The hang (see "Things you should know") was first seen as a
timeout in a full direct-agent run (b060f1ea, retained) and bisected with repeated recorded runs of that one test: 40/40
passed at the stack base (f2a44cda), 80/80 with the lost-setting-answer PR (4) on top (beefb9dd), a hang after 24 passes
with the status-ordering PR (5) (6019fa31, retained), and 80/80 with the fix (89a47e0d).

Reused: `cargo clippy -p farhelm-gui --all-targets -- -D warnings` from the regression-test PR (7), since no desktop
code changed after it.

Skipped: the full test battery and the end-to-end suites, since every product change is confined to the direct-agent
driver, runtime and desktop view, whose unit suites ran at the tip (the stack also touches a test-only fake in the helm
client crate, used by the desktop tests that ran). Pre-existing and untouched by this stack: clippy of
`farhelm-helm-client --all-targets` fails on a dead-code lint in the helm's notification settings code; `spec-for check`
gives 505 warnings, one naming a file here (the direct-agent module does not declare its use of the protocol crate's
launch module).

### Review gate

Every PR had a fresh code review; PRs whose fixes changed behavior were reviewed again. The PRs that edit spec files had
a spec-compliance review before their first push: the overlong-reply PR (2) reviewed, then corrected locally; the
stale-click PR (3) reviewed clean at this revision; the lost-setting-answer PR (4) reviewed, then verified via delta
review; the saved-state PR (6) reviewed, then corrected locally; the Guarded mode PR (10) reviewed clean, then corrected
locally (comments only).

Whole stack: a spec-compliance review of the full stack, split in two, found the setting-change warning (8) missing from
the product rules. Its PR now states it (searchable: R-A6JEC), with a design-history entry for its accepted gap. A fresh
review of that addition found it compliant and asked only for the history entry. Nothing needed your decision. Only spec
text changed after the last test runs, so they still cover the tip.

### Landing

#### What else landed, and how it met this plan

Since this plan's stack was started, main gained the plan prompt-history-drafts (the desktop direct-agent editor's
history recall, command-name escaping and kept drafts), the v0.47.0 release, trailing-review records, and a fix to two
supervisor test fixtures on macOS. This plan was the only one in the round. Neither side changed the wire protocol or a
database schema.

The rebase conflicted only in bookkeeping files. The triage archive and the desktop direct-agent design history had
entries appended at the same spot on both sides; both were kept. The third conflict needed a call:

- **Release notes.** The executor's report says Antigravity (ACP) was only in 0.47.0 release candidates, so each PR
  added a note for the release curator to that feature's existing release-note draft. Since then v0.47.0 shipped as a
  stable release with Antigravity (ACP) in it, and that release's changelog absorbed the draft, so it no longer exists.
  v0.47.0 includes everything this stack was built on, so all nine bugs it fixes reached users in v0.47.0; the fixes
  themselves ship in the next release. The landing moved each PR's note into a release-note draft of its own, written as
  a fix to behavior that shipped in v0.47.0, in the same PR. The seventh PR, which only adds a test, has none.

Apart from that move, each PR's own changes were identical before and after the rebase.

The cross-plan review (the monitor's own and an independent reviewer's) found no interaction that needed a fix. The
desktop PR that ignores a slash-menu click drawn before a reconnect and prompt-history-drafts edit the same click
handler and slash menu, but different parts of them, and the merged code does both checks. A prompt the editor puts back
after a reconnect changes the editor's text, so a click pressed before it already does nothing under the existing check
that the text is unchanged; the two changes cannot let a stale click through.

Several review findings queued after the stack was started sit near code this stack changed and stay open, unfixed by
it; whoever triages them should know:

- A click on a slash-menu frame that was drawn for a key event but not yet shown can still run the row now under the
  pointer (`trailing-slash-menu-click-on-unshown-frame.md`). The new comment in the click handler calls that sub-second
  window acceptable for the reconnect case; that finding argues the opposite for `/clear`.
- The finding about an overlong agent line being read back in pieces
  (`trailing-direct-lines-feed-overlong-whole-json.md`) still applies, but its test sketch no longer compiles after the
  second PR renamed what the line reader reports.
- The status-ordering PR now publishes a session's status while holding the session's state lock, always taking that
  lock first. Fixes for the open findings about status publishing (`trailing-deferred-catchup-early-publish.md`,
  `trailing-direct-close-if-drops-retained-core-status.md`) must keep that order, or they risk the kind of hang the
  report describes for the status-ordering PR.

#### Reviews at landing

The spec-compliance review ran on the rebased stack as two reviewers, each checking half of the product rules this stack
touches. One half was clean. The other asked for two wording fixes in this work, both in the supervisor's direct-agent
rules and neither changing behavior:

- The sixth PR reworded the summary of the rule on unreadable saved agent state and lost one case its detail still
  covers: state written by a newer supervisor, after a downgrade, is left alone too. The summary names it again (in
  #5637).
- The eighth PR added the new warning, when the agent answers a setting change without making it, to the detail of the
  rule on applying settings, but not to its summary. The summary now says so, the user's own `/model` and `/effort`
  included (in #5641).

Both only restate, in the rules' summaries, behavior that the rules' details and the code already reviewed in this stack
establish. Neither brings another rule into scope, and both pass the spec checker, so they were made without another
review.

The report notes that the fourth PR changed the wording of the YOLO marker's product rule without the plan listing it
(searchable: R-X3YRS). The landing review judged it as well: the marker is display only, the change only adds a case in
which the shield shows YOLO, and it extends the promise you approved on 2026-12-08, that a direct agent's switch to an
unrestricted mode mid-session latches the YOLO shield, rather than contradicting it. It does not need your decision.

#### Things you should know

The report's changelog note is no longer true, as described above: each fix now has its own release-note draft, written
as a fix to behavior that shipped in v0.47.0. The report's opening line that Antigravity (ACP) is not yet in a stable
release is also out of date; it shipped in v0.47.0. The release curator may want to fold the saved-state check (which
only matters for corrupted or hand-edited state) and the Guarded mode-name tightening (no agent is known to offer such a
mode) into a single line or drop them. Everything else in the report stands, including its follow-ups.

#### Checks

Checks run now, on the plan's rebased stack before the landing's spec fixes:

- On the arm64 Linux test worker: `cargo clippy -p farhelm-supervisor -p farhelm-gui --all-targets -- -D warnings`
  (clean), and through `python3 scripts/record-test-run.py`: the supervisor's direct-agent tests
  (`cargo nextest run -p farhelm-supervisor --lib` filtered to `direct_agent::` and `direct_agents::`, aaac62ab: 330
  passed); the desktop app's direct-agent, drafts, session list and permission tests
  (`cargo nextest run -p farhelm-gui --lib` filtered to those modules, 4b72a40f: 994 passed); and, after
  `cargo build -p farhelm --bins`, the end-to-end direct-agent module
  (`cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/)'`, efbe960f: 27 passed; one test of the login
  shell protocol under zsh skipped itself because the worker has no zsh). The end-to-end run was added at landing
  because the stack changes the order in which the supervisor publishes a session's status, and only that module drives
  it through a real helm and supervisor.
- Locally: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the changed files; the
  changelog lint (13 drafts); `python -B scripts/check-test-sleeps.py` (0 unexplained).

Checks run now, after the fixes: every local check in the previous item again, and the spec routing of the fixes against
the reviewed head (nothing newly routed).

Reused for the final head: the worker's clippy and test runs above, which ran before the spec fixes. The fixes changed
only spec text, which neither builds.

Skipped: the rest of the Rust workspace and the JavaScript, desktop, installer and provisioning tests. The stack changes
only the supervisor's direct-agent driver and runtime, the desktop direct-agent view and the session list's marks, whose
tests ran, and what main gained since its base shares no code with them beyond the desktop editor covered above.
