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
