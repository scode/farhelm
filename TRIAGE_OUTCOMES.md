# Triage outcomes

## trailing-closed-run-discards-later-in-flight-prompts.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`c755f4a1f`) by source inspection. When a direct agent exits with several prompts
  unread, the app keeps the text of none of them. The count is already shown (#6074); lost attachments are not counted.
- Decision: Not asked again. On 2026-12-23 the maintainer reviewed the council's decision on this case
  (`product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md`): "Yes to getting the messages back. No to
  the limit because of the reasons we just discussed." The text is kept by the supervisor on the host, not in the open
  view, so it survives switching sessions and closing the app.
- Completion criteria: After an agent exits and restarts, Up recalls the full text of every prompt it never read, also
  after switching sessions or closing the app. Farhelm says how many it never read and whether attachments need adding
  again, and resends nothing by itself. Update R-A70GF and R-ACCKR. The `TODO.md` entry under "Plan follow-ups" about
  the host keeping undelivered prompts is the same work: schedule them as one plan and remove both.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## set-aside-draft-lost-on-session-switch.md

- Outcome: `fix spec+code`
- Assessment: You are writing a long message, press Up to reuse an older one and send that. Your draft is still there
  under Up, until you open another session and come back. Confirmed. The likeliest of the eight: only ordinary keys.
  Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Between `highest` and `high`.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-F8PMQ.
- Completion criteria: Keep this history per session while the app runs; about 100–180 lines. Covered by a test. The
  rule states the behavior. If this turns out to need a lot of complexity for something rare that matters little, block
  and bring it back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-bind-run-clears-retracting-on-replacement.md

- Outcome: `fix spec+code`
- Assessment: You press Escape to take back a waiting message and the agent restarts at that moment. The message is
  nowhere: not in the queue, the box, or the history. Confirmed. Unlikely. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-A70GF.
- Completion criteria: Put it in the history and mention it; about 40–70 lines. Covered by a test. The rule states the
  behavior. If this turns out to need a lot of complexity for something rare that matters little, block and bring it
  back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-multiple-before-clear-in-flight-dropped.md

- Outcome: `fix spec+code`
- Assessment: You send messages, run /clear, and the connection drops. Farhelm names only the first, and Up brings back
  none. Confirmed. Unlikely, more so on a fast link. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-A70GF.
- Completion criteria: Keep and count every one; about 60–100 lines, done with the previous one. Covered by a test. The
  rule states the behavior. If this turns out to need a lot of complexity for something rare that matters little, block
  and bring it back. Related fix: see `trailing-bind-run-clears-retracting-on-replacement.md` (here or in the archive).
- Execution: planned in `plans/queue/keep-typed-messages.md`

## restart-unwritten-prompt-unnamed.md

- Outcome: `fix spec+code`
- Assessment: You send a message to a stuck agent, then restart it. The conversation shows the message as sent, but no
  agent got it and nothing says so. Confirmed. Low to moderate. The text usually stays readable. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced. Bucket: `high` fits better.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-ACCKR.
- Completion criteria: Warn that it may not have been delivered; about 100–160 lines. Covered by a test. The rule states
  the behavior. If this turns out to need a lot of complexity for something rare that matters little, block and bring it
  back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-reattach-snapshot-before-old-link-removed.md

- Outcome: `fix code`
- Assessment: Farhelm reconnects just as you send or take back a message. A sent one can come back as unsent and also
  run; a taken-back one can vanish. Confirmed order of events. Very unlikely. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested.
- Completion criteria: Close the old connection before taking stock; about 40–80 lines. Covered by a test. If this turns
  out to need a lot of complexity for something rare that matters little, block and bring it back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## waiting-delete-runs-after-takeover.md

- Outcome: `fix spec`
- Assessment: You confirm a Delete that has to wait. Another Farhelm takes the host over, and the Delete then goes
  ahead. Confirmed. Very unlikely, and it does exactly what you confirmed. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-S6GA7.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## agent-stop-approval-ends-newer-run.md

- Outcome: `fix spec`
- Assessment: An agent asks to stop a session. Before you answer, someone restarts it. Allow stops the new agent. Partly
  correct: the card says it stops the session's agent and tabs, and that is what happens. Checked on main (`c755f4a1f`)
  by source inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-1K60C.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## just-opened-tab-closed-uncounted.md

- Outcome: `fix spec`
- Assessment: You open a terminal tab and press Delete within about a second. The question counts one tab and closes
  two. Partly correct: the uncounted tab is one you couldn't have typed in yet. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-7KJS4.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## mac-uninstall-deletes-oddly-named-mount.md

- Outcome: `fix spec`
- Assessment: You mounted a disk inside Farhelm's own program folder on a remote Mac, and its name contains “ on ” or “
  (”. Uninstall misses it and deletes its files. Confirmed by reading. Practically never happens. You said earlier to
  leave such names alone. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-KKKEH.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## recalled-agent-clear-runs-farhelm-clear.md

- Outcome: `fix spec+code`
- Assessment: You pick the agent's own /clear from the menu, cancel with Ctrl+C, then bring the line back with Up and
  press Enter. Farhelm's /clear runs instead. Partly correct: the box says /clear and that runs. No agent offering its
  own /clear was checked. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like
  `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-51AQN. Replaced later on
  2026-12-24, when the maintainer approved the redesign in `efforts/direct-agent-slash-and-clear.md`: a draft now
  records which command was picked, which covers this case without extra work, so it is fixed instead of accepted.
- Completion criteria: The agent's own `/clear`, picked, set aside with Ctrl+C and brought back with Up, runs as the
  agent's. Covered by a test. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## ctrl-c-interrupts-next-queued-turn.md

- Outcome: `fix spec+code`
- Assessment: You press Ctrl+C just as the agent finishes, and it stops your next waiting message's work instead. Partly
  correct. A very short window; the stopped message can be recalled with Up. An existing rule accepts early input like
  this, but not by name. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-HCKBW. Replaced later on
  2026-12-24, when the maintainer approved the redesign in `efforts/direct-agent-slash-and-clear.md`: a stop now names
  the turn it is aimed at, which covers this case without extra work, so it is fixed instead of accepted.
- Completion criteria: Ctrl+C, Escape and Stop turn never stop a turn that began after the one on screen. Covered by a
  test. The rule states the behavior.
- Execution: planned in `plans/queue/stop-first-then-clear.md`

## trailing-retired-grok-launcher-search-hides-grok-build.md

- Outcome: `fix code`
- Assessment: You choose Clone or "Replace with…" on an old Grok session, whose agent Farhelm no longer offers, and type
  "grok" in the search box to pick the new one. Farhelm finds nothing and tells you to enter a model in a field that
  isn't there. Clicking the new agent's button works. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. launcher/search.rs, search() (about 606-640): harness keeps a retired agent, so names_agent &&
  harness.is_some() turns "grok" into a model query with no rows, and empty_message says "No model matches. Enter a
  custom model ID in the Model field instead." The form hides that field for a retired agent (launcher/view.rs, the
  is_retired branch at about 2225). offered_by (191-198) and needs_harness (111) likewise turn a bare "yolo" or
  "guarded" into a session name. The code's comment gives the reason for the model scope ("a missing model cannot switch
  agents"), which does not apply to an agent nobody can launch. Typing "grok b" or "harness:grok" works. Not verified:
  Read from source, not run. Bucket: `high`. `other` fits better: only owners of old Grok sessions meet it, and the
  visible agent button works.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Treat a retired agent as no agent chosen when the search decides what a word means, and add
  search tests for "grok", a model and a permission word. The queued shell-chosen-search-cannot-switch-to-grok.md is in
  the same lines and can be fixed with it. About 50 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## trailing-direct-agent-scroller-missing-hover-modality.md

- Outcome: `fix code`
- Assessment: In the Farhelm interface the pointer rests on a link and the user presses a key. The link's address
  display or explanation goes away, and it does not come back until the mouse moves. In a terminal the same thing keeps
  working. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The transcript's hover handler
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:9645) does not ask to be independent of the last input device, while
  the terminal's does (terminal/attached.rs:2540), as do several other controls. By default GPUI reports the hover as
  ended after keyboard input (vendor/gpui/src/elements/div.rs:1799-1820; window.rs:6830). The links code then treats the
  pointer as gone (direct_agent/links.rs:1054), and the after-paint lookup returns early (:1087). No comment marks this
  as deliberate. Not verified: Not run; existing tests do not press a real key while hovering. Bucket: `high`. other is
  arguable: moving the mouse restores it. What settles it: R-NFHM0: "after every paint, while the pointer rests over the
  transcript with no press or selection drag under way, the hover is looked up again where the pointer is". R-FV5SS:
  "Moving the pointer off the link lowers the explanation"; a key press does not move the pointer.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Set the same hover mode as the terminal on the transcript, with tests that press a real key while
  the pointer rests on a link. About 50 lines, tests included. Size gate: if the diff goes over about 100 lines (code,
  tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and
  brings the item back to the maintainer.
- Execution: planned in `plans/queue/direct-composer-keys.md`

## trailing-failed-retired-yolo-write-silently-dropped.md

- Outcome: `fix code`
- Assessment: You choose to always allow YOLO on a host and then edit the launch while that choice is being saved. If
  the save fails, the launcher says nothing. The error appears only on the host's row in Hosts, and the host keeps
  asking. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:~680-690: on a refusal it only marks the attempt failed,
  which does nothing once an edit has dropped the question; the success branch does report the stale answer. Corrected:
  the failure is not lost altogether. The operations store keeps it (operations.rs, settle) and the host's row shows it
  (hosts.rs:606, 1065), but that is behind the launcher. R-0GZCQ and R-Y0FQK describe what happens when a launch changed
  under the answer; neither describes the failed save. Bucket: `high`. Other fits better: very rare, the outcome is the
  safe one, and the error is visible elsewhere.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: In the refused branch, when the question is gone, show the refusal in the launcher the way the
  success branch shows its notice. About 55 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-launcher-start-recents-slot-keyed.md

- Outcome: `fix spec+code`
- Assessment: You press on a recent setup in the launcher just as the list refreshes underneath. When you release, the
  form is filled from whichever setup moved into that place. Nothing starts until you press Launch. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/launcher/view/search/start.rs:~306 names each row by its position, so a press that began on
  one setup completes on its replacement. A click only fills the form (take_start_choice); Enter is unaffected because
  the highlight follows the setup. R-SAMRN says such names are never derived from indices; R-WHFSN covers removal
  mid-press only for search results and templates. About 69 uses of the position-based name sit in tests, golden files
  and two docs screenshot scripts (scripts/docs-shots/start-a-session.py, release-notes.py), which is most of the cost.
  Not verified: How often the recents list changes while the launcher is open and being clicked. Bucket: `high`. Other
  fits better: very rare, and a wrong fill is visible and starts nothing.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix spec+code`.
  Rules to change: R-WHFSN.
- Completion criteria: Name each row by the setup it shows, as search results do, and extend the mid-press rule to
  recents. Most of the diff is updating tests and docs scripts. Alternative: remember the pressed setup and ignore a
  release on another. About 130 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## trailing-escape-frame-reuse-across-reconnect-and-overlays.md

- Outcome: `fix code`
- Assessment: The connection to a session drops and comes back while a prompt is waiting to be sent to the agent. If the
  user presses Escape at the moment the view returns, Farhelm can withdraw a waiting prompt other than the one last seen
  on screen, or act on the running turn. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  The record of what Escape would act on is captured with an empty context
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:9583), and capture reuses the earlier record when value and context
  are equal (prompt.rs:1254-1269). A waiting prompt is identified by a bare number (view.rs:1470), and those numbers
  start again in a new supervisor process (R-ACCKR). Only hiding the tab clears the record (:2569); going inert
  (:2593-2624) and a changed stream (:3650) do not. Not verified: The window is about one frame after the view is live
  again; not reproduced. Bucket: `high`. other fits on likelihood.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Tie the record to the current connection and clear it when the view goes inert or loses its
  connection, as the queued plan does for the clear command. About 70 lines, tests included.
- Execution: planned in `plans/queue/stop-first-then-clear.md`

## trailing-host-own-sessions-help-contradicts-commands.md

- Outcome: `fix code`
- Assessment: In a host's settings you turned on "Run farhelm commands without asking". The text under the switch above
  it still says that agents must ask before managing sessions on this host, and that other hosts and launch templates
  need your approval. Neither is true any more, and a bracketed remark at the end is the only hint. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. hosts/settings.rs, Permission::help (about 633-650): the
  OwnSessions text depends only on its own switch and appends "(Already covered because …)" when Commands is on. The
  Commands arm right below does adapt to the other switch and says that agents "can manage sessions on any host and edit
  or delete launch templates without asking". The function's doc promises "the behavior the shown values give".
  each_permissions_help_follows_its_switch (hosts/settings/tests.rs:1532-1577) pins the current words. R-4WE27 wants the
  help to explain "the requests that still ask". Introduced by 6add9ae0f. Bucket: `high`. `other` fits better: the
  switch that grants the access describes it correctly right below, and the bracketed remark flags the overlap. No route
  to a wrong security setting is established.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: When the broader switch is on, replace the text with one sentence, for example: "Run farhelm
  commands without asking" is on, so agents on this host already manage sessions on any host without asking. This switch
  keeps its own value for when that is off. About 30 lines, tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## trailing-tensorlake-resume-on-suspending-stalls-120s.md

- Outcome: `fix code`
- Assessment: You press Resume, or start a session, just as Tensorlake is suspending the sandbox. Farhelm shows Resuming
  for up to two minutes and then says that it did not finish, although the sandbox has simply suspended. Meanwhile you
  can't suspend, update or delete that sandbox; pressing Resume again afterwards works. Partly correct. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. transition() sends resume for any state but running, takes a
  Conflict as 'changed elsewhere', and then polls until running, terminated or resume-failed, so a sandbox that settles
  as suspended is polled until the 120-second deadline (crates/farhelm-helm/src/tensorlake/lifecycle.rs:203-345,
  conflict arm at about 289). The app hides Resume once it has seen the suspension
  (crates/gui/farhelm-gui/src/hosts/offers.rs:395-417), so this needs a click or an automatic start in the gap before
  Farhelm notices. The host's provisioning lock is held meanwhile (R-3R5N9). The failure releases the hold (R-DMR7M).
  Correction: if Tensorlake accepts a resume while suspending, nothing goes wrong. Not verified: What Tensorlake answers
  to a resume of a suspending sandbox (409, or accepted and queued). The specs and lore record nothing. Bucket: `high`.
  other fits better: a narrow window, a bounded wait, and a second Resume works.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: When resuming a sandbox that reads Suspending, wait until it reads Suspended and then send resume
  within the same 120 seconds. The other shape refuses at once, saying to wait for the suspension to finish, as sandbox
  creation already does. About 60 lines, tests included. Follow the council decision of 2026-12-23, which the maintainer
  agreed with: refuse at once and say why.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## trailing-macos-modifier-dedup-drops-post-focus-press.md

- Outcome: `fix code`
- Assessment: On a Mac you hold Right Option to dictate for the first time and the system asks for microphone access,
  which takes you out of Farhelm. After you allow it and come back, the next press of the key does nothing, and only the
  second one starts dictation. With Left Command as your dictation key, the same can happen after switching away with
  Cmd+Tab. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Modifier events that match the
  last one seen are dropped (vendor/gpui_platform_macos/src/window.rs:3304-3317, 3337-3349), and neither saved value is
  cleared when the window gains or loses focus (window_did_change_key_status, 3575-3661). A release made in another app
  is never seen, so the next identical press looks like a repeat. After that the release arrives alone and starts
  nothing (voice/mod.rs:248-285). Farhelm resets its own tracking on losing focus for exactly this reason
  (focus.rs:607-612). The test at window.rs:4511 checks only the comparison. Not verified: Whether macOS sends the
  window a modifier event of its own when it becomes active, which would hide the problem, needs a try on a Mac. How the
  permission prompt affects focus was also not observed. Bucket: `high`. `other` is arguable, since pressing again
  works. Failing right after granting the permission makes a bad first impression, which supports `high`.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Clear the saved modifier state when the window's focus changes, in the vendored file and its
  patch, with a test of the clearing. About 30 lines, tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## trailing-lone-modifier-chord-leaves-voice-error-pill.md

- Outcome: `fix spec+code`
- Assessment: With voice dictation on a single modifier key, holding that key to type a character or shortcut in a plain
  terminal tab shows a message that dictation works only in an agent's main tab. The message stays for eight seconds
  although the user never asked to dictate. The typed character still arrives. Confirmed. Checked on main (`230cbcdb1`)
  by reading the code, not reproduced. In crates/gui/farhelm-gui/src/actions.rs (about 895-925) a pending key press is
  kept only while its cancel hint applies, and that needs a recording that is opening or listening
  (voice/controller.rs:215). A refused press shows an error instead, so it is dropped at once, and the later key that
  joins the chord has nothing to discard. The refusal text is set in the controller's press_shortcut (about :400). Not
  verified: Not run on a Mac. Bucket: `high`. other fits: it is a misleading message, and typing is unaffected. ordinary
  holds only for users of a single-key dictation shortcut.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix spec+code`. Rules to change: R-6VHWT.
- Completion criteria: Two shapes. (a) Remember a refused press and clear its message when another key joins. (b) Show
  the refusal only when the key is released alone. About 65 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/voice-stops-and-sends.md`

## trailing-voice-overlay-readiness-missing-aria-live.md

- Outcome: `fix code`
- Assessment: You hold the dictation key on a Mac while using a screen reader. On screen the indicator changes from
  Opening microphone to Listening, speak now, but the screen reader does not say so. You have to guess when to start
  talking and may lose your first words. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  The status has a role and a name but no value and no live setting (voice/overlay.rs:201-206); the comment above it
  says it is meant to announce the instruction (overlay.rs:185). The Mac accessibility layer announces only nodes with
  both (accesskit_macos-0.26.3/src/event.rs:228-240, 293-303). Only two places in the app set it today,
  session_pane/trust_band.rs:447 and launcher/view/checkout.rs:1037. The elapsed-time part of the original finding is
  reported there as already fixed. Not verified: Not tried with VoiceOver. Bucket: `high`. Borderline: it affects every
  dictation by a screen-reader user, which supports `high`; the group is small, which supports `other`.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Give the readiness status its words as a value and a polite live setting, as the workspace-trust
  hint has, leaving the running clock out. About 30 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## trailing-voice-notice-banner-static-label.md

- Outcome: `fix code`
- Assessment: You dictate to an agent on a Mac using a screen reader. If the recording times out, is thrown away because
  its host disconnected, or Farhelm cannot confirm that the microphone stopped, a red notice appears but is not read
  out. You only find it if you go to the notices yourself. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. The notice is drawn as plain text with a value (main_view.rs:628-631), whose role is Label
  (vendor/gpui/src/elements/text.rs:182-192), inside a region with no live setting (main_view.rs:548-563). The Mac
  accessibility layer announces a node only when it has a value and a live setting on itself or a parent
  (accesskit_macos-0.26.3/src/event.rs:228-240, 293-303; accesskit_consumer-0.38.0/src/node.rs:889-893). The text is
  readable once reached. The other window notices have the same gap, so the finding applies to the whole notice area,
  not only voice. Not verified: Not tried with VoiceOver. Bucket: `high`. `other` fits better: the text is there to be
  read, and it affects screen-reader users after a failed recording.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Make the notice area announce new notices politely, which covers every window notice at once. Or
  do it for the voice notice only. About 40 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## trailing-cancelled-sandbox-inline-ghost-tab-stop.md

- Outcome: `fix code`
- Assessment: You press Launch, then cancel the question about creating a sandbox. The launcher keeps a small extra gap
  and an invisible stop, so one press of Tab seems to go nowhere until you edit something or launch again. Partly
  correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. All under crates/gui/farhelm-gui/src.
  sandbox_inline (launcher/view/sandbox_question.rs:188-192) lacks the is_open check that the matching YOLO and hook
  questions have. An answered question draws an empty element (prompt.rs:1035), and the footer still wraps it as a
  notice region (launcher/view.rs:3370), which becomes a Tab stop when nothing inside it is one
  (components/dialog.rs:726-765). Corrected: the finding also says a template refusal is swallowed behind the closed
  question. It is not. Template refusals are drawn beside the command field (launcher/view/search.rs:861), not in the
  footer alert (launcher/view.rs:3142), and every submit (view.rs:1686) and edit (view.rs:1123) clears the old question.
  I found no ordinary route to a hidden refusal. Not verified: Not run; the ghost stop follows from the source. Bucket:
  `high`. Other fits better: with the hidden-refusal half wrong, only a stray Tab stop and a gap remain.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Give the sandbox question the same is-it-open check its two siblings have, and update its two
  callers. About 30 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-scrollable-question-drawn-bounds-clipping.md

- Outcome: `fix code`
- Assessment: In a small window, the question about creating a billed sandbox scrolls. Its confirm button accepts a key
  press even when only a sliver of it shows, or in the instant before a scroll is drawn. You have already had the terms
  on screen by then. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:198-213 refuses the answer only if focus.rs:1311
  (fully_clipped) says the button is entirely out of view, judged from the last drawn frame. So a one-pixel sliver
  counts as visible: confirmed. Corrected: the timing half needs two keys inside one display frame, a few milliseconds,
  which is not a human double press unless the app has stalled; the finding's summary overstates it. R-5NHH8 accepts
  sub-second early input, though R-YT23K keeps named guards such as this one.
  plans/queue/questions-need-a-fresh-click.md PR 6 moves this check but leaves this item out of scope in so many words.
  Not verified: How often a stalled app would let two keys land in one frame. Bucket: `high`. Other fits better: very
  rare, and nothing is created that was not named on screen.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Require the button to be fully visible, judged after the pending scroll is applied; do it in the
  shared prompt code together with the plan's PR 6. A smaller shape fixes only the partial-visibility half. About 70
  lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-snapshot-build-buttons-missing-action-frame.md

- Outcome: `fix code`
- Assessment: You press Enter on Build snapshot in Settings in the instant another build of the same recipe finishes.
  The button has already turned into Rebuild underneath, so Farhelm starts a second paid build that replaces the
  snapshot just made. In the New sandbox form, a key pressed just as a build fails can likewise start a paid retry
  before you see the failure. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Settings
  captures whether the snapshot was missing when the button was drawn (settings/recipes/places.rs:283-291) and start()
  rebuilds if it was drawn as present (settings/recipes/build.rs:326-334). GPUI can draw a changed window before
  dispatching a key, so a frame drawn but not yet on screen counts. The comment at build.rs:319-321 accepts that
  deliberately: "A key press that lands on a Rebuild drawn but not yet seen acts as delivered (R-5NHH8)". The launcher
  always sends a missing-only build (launcher/view/recipe_build.rs:189-205), so it can never replace a snapshot; what
  remains there is an early Retry or a build of the next recipe after rows shift. Not verified: Not run. The shifted-row
  route needs a key press to force a redraw just before a click; no test shows it. Bucket: `high`. `other` fits better:
  a narrow window and one extra paid build, with no work lost.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Accept a press on these build buttons only once the frame showing that button and recipe has been
  on screen, using the guard other Settings buttons use. About 110 lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## trailing-reopened-runtime-lost-prompt-unwarned.md

- Outcome: `fix code`
- Assessment: You send a prompt in the Farhelm interface while the agent's host process is stuck, and then try Delete or
  Restart, which fails. The session comes back, but the prompt you sent is gone and nothing says so. In the same
  situation, prompts you had just removed from the queue can come back and be sent. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. A runtime reopened after the failure is given the closed one's
  queued prompts (crates/farhelm-supervisor/src/service/core/direct_agents.rs:4061-4092;
  direct_agent/runtime.rs:3191-3213), but when it adopts the host it warns only by comparing with an earlier live core,
  which it doesn't have (runtime.rs, just after reconcile, about 4176-4181; 1642-1684). The handed-over prompts are used
  only if the host never comes back (3529). Messages already sent but not yet saved, and removals not yet saved, are not
  handed over at all. Every accepted input asks for a save at once, so on a healthy host the window is about one round
  trip. Not verified: How often a stuck host fails a Delete or Restart and is adopted again later. Bucket: `high`. other
  fits better: a very narrow window and a prompt that can be retyped.
- Decision: One question settled 25 findings: "Can these very rare cases stay as they are, although the result would
  matter?" The maintainer chose "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" on
  2026-12-24: Fixes the cases where Farhelm acts on a machine or service it didn't check, weakens an approval, leaves an
  agent running unseen, or loses your words or a control you need. Leaves lost notices after a double failure, very
  narrow moments, and what you accepted before. Retry on a failed sandbox deletion is among the 13; you called it
  harmless twice in November. For this finding that means `fix code`.
- Completion criteria: Hand the unsaved messages and unsaved removals over along with the queued prompts, and at the
  first adoption give the same warnings as after a lost connection. About 130 lines, tests included.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-cutoff-prompt-note-claims-not-received.md

- Outcome: `fix code`
- Assessment: In Farhelm's own chat view you send a message and the connection drops at once. The agent got it and
  worked for so long that the reconnected view no longer shows that far back. Farhelm puts the message back in the box
  and says it was dropped "before this prompt was received", so pressing Enter makes the agent do the work a second
  time. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Current main.
  direct_agent/view.rs:920 UNSENT_TEXT is "Connection dropped before this prompt was received. It's back in the
  editor.", drawn for HandedBack::CutOff at 9131. settle_cut_off (3467-3491) returns every cut-off prompt whose ID is
  absent and never reads transcript.earlier_omitted(), while the retraction arm beside it does (3414).
  transcript.rs:1569 says has_prompt false "proves nothing by itself". The sibling words are already uncertain (983-985,
  UNSENT_NAMED_TEXT). R-6A50T says such a prompt "may still have been delivered". R-A70GF accepts the hand-back and
  elsewhere calls this very note "the unconfirmed note", which its words are not. The second record's stronger claim
  also holds: bind_run marks a waiting cut-off prompt as waiting, which selects REPLACED_UNSENT_TEXT, "so this prompt
  wasn't sent" (1050, 1112). The wording dates from 6add9ae0f. Not verified: Read from source, not run. How often a
  cut-off send meets a trimmed or cleared transcript is not known. Bucket: `high`. `high` fits, at its low end. A
  duplicate run needs the user's own Enter, so it is not `highest`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Word the note as unconfirmed ("Connection dropped before this prompt was confirmed. It's back in
  the editor.") and keep the "wasn't sent" words for prompts that surely never went. Optional second step: when earlier
  rows are missing, keep the message under Up instead of in the box, as for a take-back. About 40 lines, tests included.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-retracting-missing-before-clear.md

- Outcome: `fix spec+code`
- Assessment: In Farhelm's chat view you take back a waiting message with Escape, run /clear right away, and the
  connection drops before either is confirmed. The message then returns to the box of the new conversation as if the
  agent never got it. If the agent had in fact already run it, Enter runs it again. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. Current main. Retracting (direct_agent/view.rs:1384-1397) has no
  mark for a /clear. run_slash marks only in_flight (5343-5349). settle_stale (3409-3419) takes the never_sent arm when
  the new snapshot is whole and lacks the ID, which a fresh conversation always is. The later correction in the file
  also holds: the usual outcome of this sequence is that the take-back succeeded and putting the message back is right,
  and the app cannot tell the two apart. Not verified: Whether the bad case can happen in practice: it needs the agent's
  output delayed for that message's whole turn while the user's input still arrives. Bucket: `high`. `other` fits better
  on what is established: the double-run route is likely but not shown. The file raised it to `high` for having the same
  consequence as the cut-off note.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-A70GF, R-DBDAA.
  Replaced later on 2026-12-24, when the maintainer approved the redesign in `efforts/direct-agent-slash-and-clear.md`:
  the host now records what became of each message, which covers this case without extra work, so it is fixed instead of
  accepted.
- Completion criteria: After the reconnect the app settles the message by the host's record: it comes back if it was
  taken back or never arrived, and is otherwise dropped or called possibly delivered. Covered by a test. The rule states
  the behavior.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-rehydrate-failed-discards-recovery-warnings.md

- Outcome: `fix code`
- Assessment: You send a message to a chat-view agent just as its connection drops while its old conversation is being
  reloaded. Farhelm warns that the message may not have arrived, but if the reload then fails, the older conversation
  comes back without the warning. You can believe the agent got the message. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/farhelm-supervisor/src/direct_agent/runtime.rs:1901-1905: when a reload
  fails, the kept transcript replaces the replay and no warning is issued again. runtime.rs:1642-1678
  (warn_about_lost_input) writes the warning into the replay transcript and into repeat_recovery_warnings, which only
  fresh_transcript (1852) reads back. runtime.rs:2044-2060 (notice) copies only checkout-preparation notices into the
  kept transcript. The finding holds as written. It needs three things together: a connection lost before the accepted
  input's urgent checkpoint, a reload running at that moment, and that reload then failing. Not verified: Whether the
  shipped Antigravity agent ever continues a conversation through the reload route rather than a plain resume. Bucket:
  `high`. `other` is defensible: three unlikely events must coincide, and the feedback itself says triage may lower it.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Issue the kept warnings again after the old transcript is restored, or copy them into the kept
  transcript when they are made, as checkout notices already are. It could be folded into the held plan's PR 5. About 40
  lines, tests included.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-restart-fallback-stale-queued-warnings.md

- Outcome: `fix code`
- Assessment: You restart a chat-view session just as a /clear finishes. The new run's warnings about messages that were
  never sent come from a moment earlier, so a message you queued in between is dropped without being named, or one that
  was sent is listed as unsent. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-supervisor/src/service/core/direct_agents.rs:3447-3452 prepares the carried run when Restart is
  decided. 3556-3565 prepares it again after the old run closes, but falls back to the earlier one on any error, and
  restart_carry (869-921) returns an error for a changed conversation before it looks at the queue. R-BQ832 allows that
  fallback for the transcript only. The finding holds as written. Not verified: Not run; the window is the short time
  between deciding the restart and closing the old run. Bucket: `high`. `other` is arguable because the window is so
  narrow, but a queued message can be dropped unnamed. What settles it: R-ACCKR: "Restart drops what the run still holds
  too ... and names each in a warning that opens the new run". R-ATSYP: "names each prompt the old run still held in a
  warning". The fix follows directly: always take the warnings from the queue at close, and keep the fallback for the
  transcript. Caveat: the held plan keep-typed-messages.md (PRs 5-6) reworks the same functions without mentioning this
  fallback, so the two should be coordinated.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Build the warnings from the old run's queue as it stood at close, even when the transcript falls
  back to the earlier copy. It could be folded into the held plan's PR 6. About 55 lines, tests included. Size gate: if
  the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the
  changelog fragment), execution blocks and brings the item back to the maintainer. The size gate was for a fix of its
  own and does not apply inside the plan named below.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## hung-checkout-mount-blocks-host-startup.md

- Outcome: `fix spec`
- Assessment: Your checkouts live on a network drive that has stopped responding, and Farhelm's background service on
  that host restarts. It waits on the drive during startup cleanup, so the whole host stays unreachable, including
  sessions that do not use the drive. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-supervisor/src/service/core.rs:9055-9073 waits for the checkout cache cleanup, which opens the checkout
  root (repo_cache.rs:246-254, spare_checkouts.rs:493-496), and 9096 waits for unfinished folder removals. Both run
  before the service accepts connections, with no deadline. R-DCCV6 accepts stalls of the local filesystem ("the
  outcomes are accepted, not defects"), while R-QQNRA lists NFS as supported for checkouts. Not verified: Whether an
  earlier startup step already blocks on the same drive, and the exact open in checkout_trash.rs. Not run. Bucket:
  `high`. `other` fits better: an unhealthy drive must coincide with a service restart, and it recovers once the drive
  responds.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-DCCV6.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State in the
  rule that a stalled network drive used for checkouts is accepted too. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## unrecorded-supervisor-blocks-updated-app.md

- Outcome: `fix code`
- Assessment: Farhelm crashes in the instant after it starts its background service. Weeks later you update, and the new
  version refuses to open. It tells you to stop a supervisor 'you started', which you never did. It keeps refusing until
  you restart the computer or end that process by hand. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. SpawnInputs::spawn starts the detached supervisor and only then calls record.write
  (crates/farhelm-desktop/src/lib.rs:1444-1465). Without a record own_supervisor returns None (lib.rs:1136) and
  plan_local_supervisor picks Reuse for one that answers (lib.rs:961). After a protocol change local_supervisor_refusal
  says 'Stop the supervisor you started for {dir}' (lib.rs:1642) on every launch. The function's own documentation
  states the first half of this. Bucket: `high`. `other` fits better: the window is an instant between two adjacent
  steps, nothing is lost, and a restart clears it. The consequence (the app won't open) is what put it in `high`.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: Smallest: reword the refusal so that it says Farhelm may have started the process itself, and how
  to end it (for example by restarting the computer). Larger: write a record of intent before starting the service, so
  the next launch can claim it. About 30 lines, tests included.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## owned-elsewhere-blocks-desktop-startup.md

- Outcome: `fix code`
- Assessment: You use Farhelm on your laptop to take over your desktop computer. Back at the desktop, Farhelm waits 30
  seconds and then refuses to open, without saying why. The button that would take the computer back is inside the
  window that never opens, so you also lose access to all your other hosts from there. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. Startup opens the window only after await_local_supervisor returns
  (crates/farhelm-desktop/src/lib.rs:786), and that needs the local host Connected (lib.rs:1736-1745).
  local_supervisor_refusal has no case for a host owned elsewhere (`_ => return None`, lib.rs:1673), so it ends in 'did
  not connect within 30 seconds' (lib.rs:1561). Discovery counts an owned supervisor as answering
  (crates/farhelm-helm/src/provisioning/backend.rs:199-201), so the launch reuses it. Only the helm's connection manager
  sends a takeover (crates/farhelm-helm/src/manager.rs:6243), and nothing clears the owner
  (crates/farhelm-supervisor/src/service/agent_relay.rs:565-612). Nothing after the wait needs a connected local host
  (lib.rs:793-812), and the hosts panel already handles the state (hosts.rs:485, hosts/menu.rs:408-430,
  session_list/status.rs:528). The rule's cited test drives the connection manager only, never desktop startup. Not
  verified: Not seen running. That the window works fully in this state is from reading; the same state already occurs
  live when a takeover happens while the app is open. Bucket: `high`. `high` is right, and it is among the most serious
  in this batch: the lockout is permanent. Not `highest`, because sessions keep running and nothing is lost. What
  settles it: R-X4HJ6: "a second helm must take it over explicitly, and the Mac app's host row shows when another
  Farhelm manages it", and "If the app's registry is lost, the host row offers the same Take over action." R-QPEP8: "A
  listed host owned by another helm shows Take over in Hosts". The row can't show or offer anything while the app
  refuses to open.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Count 'managed by another Farhelm' on this computer as ready to open, so the window shows the row
  with Take over. Add a startup test for that state. About 50 lines, tests included. Fix these together: letting the app
  open while another Farhelm manages this computer is what makes the second one reachable. (With
  `import-before-takeover-keeps-remote-entry-trust.md`.) Size gate: if the diff goes over about 100 lines (code, tests
  and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings
  the item back to the maintainer.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## cjk-punctuation-joins-printed-links.md

- Outcome: `fix spec+code`
- Assessment: When an agent writes in Chinese or Japanese and puts a web address or file path right before a full stop,
  comma or closing bracket of that language, the mark and the text after it can become part of the link. Clicking it
  opens a wrong address or finds no file. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  The web address pattern in crates/gui/farhelm-grid-model/src/links.rs stops only at ASCII punctuation, whitespace and
  box-drawing characters. The path scanner's sentence-end, delimiter and chunk-end sets in paths.rs are ASCII only.
  R-N67K8 says "Diagnostic line/column suffixes and trailing punctuation are excluded from paths"; no rule names these
  marks for web addresses. Bucket: `high`. high fits those users; other if they are thought few. The address can still
  be copied by hand.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec+code`. Rules to change: R-N67K8.
- Completion criteria: End links at the ideographic and full-width stops, commas and closing brackets, for both web
  addresses and paths. About 50 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## compose-key-types-intermediate-keys.md

- Outcome: `fix code`
- Assessment: You use Farhelm on a Linux desktop without an input method running and type é with the Compose key, an
  apostrophe and e. The agent or shell receives the apostrophe and then the é. You see the extra character and have to
  delete it each time. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. While a
  sequence is in progress, both Linux backends clear the key's text, send empty marked text and still deliver the key
  press (vendor/gpui_platform_linux/src/linux/wayland/client.rs:2225-2235, x11/client.rs:1185-1196). Empty marked text
  records no composition (terminal/attached.rs:4550-4552), so the guard at
  crates/gui/farhelm-input-mapping/src/keys.rs:125 does not apply, and every fallback to text input at keys.rs:162-188
  needs the text that was cleared. An unmodified printable key is then sent (keys.rs:460-468). Dead keys with a visible
  accent are safe because their marked text is not empty. Marked partly because the app side is confirmed but which
  desktops hit it is not. Not verified: Never observed running. Which desktops deliver raw keys rather than composing
  through an input method, and whether a compose table loads there, need a real try. Bucket: `high`. `high` is right if
  it is confirmed on a common desktop. The extra characters are visible and nothing is lost.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Treat a printable key that arrives without its text and without Ctrl, Alt or Cmd as part of a
  composition, and leave it to text input. Alternatively have the Linux backend mark such key presses. About 45 lines,
  tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## mac-ascii-dead-keys-sent-uncomposed.md

- Outcome: `fix code`
- Assessment: You type on a Mac with a layout that has accent keys, such as French or US International. In a terminal,
  pressing ^ and then e gives ^e instead of ê, every time. Accents such as ´ are not affected, and the chat interface
  was not examined. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The Mac backend
  asks for the key's characters with dead keys enabled and, when one starts, translates a space to get the bare accent,
  dropping the fact that it was a dead key (vendor/gpui_platform_macos/src/events.rs:530-600). The press then looks like
  an ordinary ^. It goes to the app before the system's text input unless composing or an input method is active
  (window.rs:3043-3114). map_key recognizes ASCII ^ and sends it (crates/gui/farhelm-input-mapping/src/keys.rs:151,
  460-468), so the system never starts the composition. The existing test uses ´ and starts from text already marked, so
  it misses this. Marked partly because the system's side is not observed. Not verified: Needs a try on a Mac with such
  a layout. Likelihood is for people using these layouts and assumes the Mac behaves as the vendored code expects.
  Bucket: `high`. `high` is right, and the strongest of the three keyboard findings if confirmed. Not `highest`: nothing
  is lost.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Either have the Mac backend report a dead key without text, which already routes it to the system
  first, or leave plain printable keys on the Mac to text input. The first is narrower but edits the vendored library
  and its patch file. About 60 lines, tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## alt-letters-dead-on-non-latin-layouts.md

- Outcome: `fix code`
- Assessment: You use Farhelm on Linux with the keyboard switched to Russian, Greek or another non-Latin layout. In a
  terminal, Alt+B to jump back a word, or any other Alt and letter shortcut, does nothing. Ctrl shortcuts still work,
  and so does Alt once you switch layout. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  A key whose character is not ASCII and differs from its label is left to text input unless Ctrl or Cmd is held; Alt is
  not excluded (crates/gui/farhelm-input-mapping/src/keys.rs:170-174). Linux text input accepts a key only with at most
  Shift held (vendor/gpui_platform_linux/src/linux/wayland/window.rs:1625, x11/window.rs:1232), so it is dropped. The
  label itself is guessed from the key's position (platform.rs guess_ascii, about 1430-1481), so the information needed
  is there, and client_action would send Alt with a letter (keys.rs:448-453). The gap is known: "the gap is recorded,
  not built around" (terminal/attached.rs:209-211), though that note does not mention losing every Alt shortcut. Not
  verified: Not run. That the keyboard library reports the plain letter while Alt is held, on layouts where Alt selects
  no level, was not checked. Bucket: `high`. `high` fits affected users, for whom it is constant; `other` is arguable,
  because nothing wrong is sent.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: On Linux, send Alt chords as keys when the label is ASCII. Accented keys with no ASCII label need
  the character sent after Escape, and could be left out. About 40 lines, tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## smooth-scroll-sends-full-steps.md

- Outcome: `fix code`
- Assessment: You use Farhelm on Linux under X11 with a touchpad, or with a high-resolution mouse wheel, and scroll
  inside a full-screen program such as a pager. Each tiny movement counts as a whole step, so a short swipe can race
  through the text. Scrolling Farhelm's own history is not affected. Partly correct. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. WheelAccumulator::consume adds up fractions only for pixel deltas and returns line
  deltas as they are (crates/gui/farhelm-input-mapping/src/pointer.rs:178-191), and the caller sends one step for any
  nonzero result (terminal/attached.rs:1494-1508), although its own doc says "one wheel message per event that moves at
  least a line". X11 smooth scrolling arrives as fractional lines, unrounded
  (vendor/gpui_platform_linux/src/linux/x11/client.rs:2540-2549, 2576-2615), and Wayland high-resolution wheels do too
  (wayland/client.rs:2746-2775). Wayland touchpads and Mac devices send pixels and are fine. Farhelm's own history uses
  wheel_pixels, which scales fractions. Marked partly because the size of the real steps is not measured. Not verified:
  How small the steps from common X11 touchpads and wheels are, and so how fast scrolling runs away, needs a real
  device. Bucket: `high`. `high` is fair for X11 touchpad users; `other` is reasonable until someone feels it on a
  device.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Add up fractional lines as pixels are added up, without the pixel damping, and send a step only
  when a whole line is reached. Add a test with fractional lines. About 30 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## question-consequences-silent-to-screen-readers.md

- Outcome: `fix code`
- Assessment: A screen reader user deletes or stops something and Farhelm asks for confirmation. The question's title
  and buttons are read, but lines in Farhelm's own words that say what will be lost are not available to the screen
  reader. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. A line of the app's own words is
  drawn as a bare string (crates/gui/farhelm-gui/src/host_text.rs, Line::render), and a bare string has no element id
  and so no accessibility node (vendor/gpui/src/elements/text.rs:314). Such lines are the summary in
  components/dialog.rs:447-453 and the question lines and reason in prompt.rs (anchored form about :1135, full form
  about :1177). The containers carry only a dialog role and the title. Lines that include a host value are exposed, so
  some questions are read in part. Not verified: Not tried with a screen reader. Bucket: `high`. Possibly highest: for a
  screen reader user every such confirmation hides its consequence. rare reflects how few users that is. What settles
  it: R-R6TZG: "All consent, warning and status text shown in the desktop app is exposed to assistive technology". The
  gaps R-R42A3 names are only approval cards and the Add host request, and it calls such a gap "a known drift to fix
  toward the rule, never a reason to change the rule".
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Give the app-worded summary, lines and reason a labelled text node where questions and dialogs
  draw them, and assert it in the prompt tests. About 90 lines, tests included. Size gate: if the diff goes over about
  100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment),
  execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## exact-command-name-loses-to-longer-one.md

- Outcome: `fix spec+code`
- Assessment: In the Farhelm interface the user types a complete slash command and presses Enter while the menu is open.
  If the agent lists a longer command starting with the same letters first, that longer one is highlighted and is what
  Enter takes. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. default_highlight
  (crates/gui/farhelm-gui/src/direct_agent/slash.rs:427-449) looks for an exact match only in menus of choices; for
  commands it takes the first row. With the menu closed, Enter sends the typed name. R-51AQN says "A choice the typed
  filter names exactly is highlighted ahead of the active one" and says nothing for commands. The wrong row is visibly
  highlighted before Enter. Not verified: Whether a supported agent today lists such a pair with the longer name first.
  Bucket: `high`. high fits if a real agent lists such a pair; otherwise other.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix spec+code`. Rules to change: R-51AQN.
- Completion criteria: Highlight a command whose name equals the typed text ahead of the first row, built-in commands
  first. About 35 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## host-menu-opens-on-remove.md

- Outcome: `fix code`
- Assessment: You re-run setup, update or uninstall on a host and Farhelm waits for your SSH sign-in. If you open that
  host's menu meanwhile, the highlight starts on the red Remove item instead of Retry. Enter then asks to remove the
  host, or removes it at once if you turned that question off, and its pins, groups and mutes go. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. hosts/offers.rs:657-678 (current_menu_offers) turns Remove
  back on while the detached sign-in holds the host, with Retry, Settings and Uninstall still disabled (offers(), busy).
  hosts/menu.rs:194-219 starts focus on the first item that can act, which is then Remove. The comment above it says
  that none of the destructive commands is where the walk starts while Settings cannot act, which is false here.
  remove.rs, start_shown, submits without a question when the preference is on. Tests: menu/tests.rs:350 expects Retry
  for an ordinary busy host, and hosts/setup/tests.rs:758 reaches the sign-in state without checking the highlight.
  R-RKE1Q allows Remove here and says nothing about the starting item. Not verified: Read from source, not run. Bucket:
  `high`. `other` fits better: Remove is visibly highlighted, normally still asks, and leaves the machine and its
  sessions alone.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Never start the menu on a destructive item: when only Remove can act, start on the first item
  drawn, as for any other busy host. Assert the starting item in the sign-in test. About 25 lines, tests included.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## host-command-refusal-hidden-from-rail.md

- Outcome: `fix code`
- Assessment: While a session is starting, which can take minutes for a new sandbox or container, you right-click a host
  in the sidebar and choose Update, Uninstall, Remove, Retry or Re-run. The menu closes and nothing happens. The reason
  is written only in the Hosts view, which isn't open. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. hosts.rs:1316-1321 (launch_in_flight) covers whole environment creates. offers.rs:657-678 does not consult
  it, so the items stay enabled; menu.rs (about 357-370) disables only Suspend and Resume for a launch, with the reason.
  Each command then writes a line and returns: update.rs, start_as; setup.rs, rerun (765-772) and refuse_during_launch;
  uninstall.rs:156-178; remedies.rs, send (about 227-237); remove.rs, start_shown (161-162) and not_started. Only
  HostsPanel draws those lines (hosts.rs:732-742). host_rail.rs:268 opens the same menu over Sessions. The routes
  without a launch hold too: setup.rs note_rerun(RERUN_MOVED_ON) and lifecycle.rs:241-252 write only under the host's
  row, and remove.rs submits with no dialog when removal questions are off (its own TODO says so). Not verified: Read
  from source, not run. I did not follow the result handling of every remedy after the user moved on. Bucket: `high`.
  Borderline; `high` holds because new sandboxes make the wait minutes long. The late routes alone would be `other`.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Disable these menu items during a launch, with the launch as their explanation, as Suspend and
  Resume already do. That covers most routes. For the late ones (moved on, or removal questions off), show the refusal
  as a notice or as the host's warning mark; that can be a second step. About 100 lines, tests included.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## refused-host-setup-silent-from-rail.md

- Outcome: `fix code`
- Assessment: You add a machine from the plus button in the sidebar, press Set up and go back to typing in a session. If
  Farhelm then refuses the setup, the only message is in the Hosts view, which isn't open. No host appears and you go on
  believing that the machine is being set up. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. hosts/setup.rs, submit_plan (about 571-590): a refusal for a new host that reopen_new declines, because
  the user moved on, only sets the panel's setup line, while the registered case beside it also calls status::failed.
  Only HostsPanel draws the line (hosts.rs:732-742). refuse_during_launch and stop_asking (both in setup.rs) end the
  same way. R-V4P1S says that such a result "shows up where it belongs … or as a notice the user can click". The tests
  use a fixture that always draws the Hosts view. Not verified: Read from source, not run. How often the helm refuses a
  setup right after accepting its plan is not known. A setup that starts and then fails registers a host and is marked,
  so it is not affected. Bucket: `high`. `other` fits better taken alone: it needs a refusal in the short time after
  pressing Set up, and adding the host again works.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: When Hosts is not showing, post a clickable notice ("Host setup didn't start") that opens Hosts
  with the line. The same notice can serve the sidebar host commands. About 80 lines, tests included.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## clone-and-browse-folders-not-tied-to-machine.md

- Outcome: `fix spec`
- Assessment: You clone a session, or pick a folder with Browse, and the launch is refused because the host's connection
  dropped. Before trying again you accept that the host entry now means a different machine. Pressing Launch again
  starts the agent in the same-named folder there, without the warning you would get for a folder from the host's
  history. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/draft.rs:638-660
  (seeded) sets folder_install None for a Clone, and edit_folder (1286-1297), which Browse uses (view/browse.rs,
  take_browsed) as do templates (templates/apply.rs, about 689), clears it. folder_moved (1216) then returns false.
  entry.rs, open_clone, compares the machine only once, at opening. request.rs:762 and 895 send the connection read at
  the press, so the helm agrees. open_waiting (launch.rs:1282-1299) shows the same draft again without rechecking. The
  field's doc (draft.rs:417-426) shows that leaving these folders unbound is deliberate. R-EJQPF lists history folders
  and New's folder only, and R-YX48Z gives the reason for the binding. Not verified: Read from source, not run. Bucket:
  `high`. `high` as recorded. It would be `highest` only if a possible agent run in the wrong folder counts as lost
  work, which is not established.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-EJQPF.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State in the
  rule that only folders from a host's history are tied to the machine they came from, and why: accepting a new machine
  keeps the entry one logical host. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## pasted-line-endings-lock-prompt.md

- Outcome: `fix spec+code`
- Assessment: You paste text copied from a Windows file or some web pages into the launcher's prompt or a template's
  prompt. The field turns read-only and shows codes in place of the line breaks. All you can do is clear it, losing
  anything you had typed there too. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The
  input component inserts pasted text unchanged at a single caret in a multi-line field, carriage returns included
  (gpui-base 1.1.0, input/base/state.rs:3789 insert_clipboard, the version in Cargo.lock; components/text_input.rs
  module docs say the same). crates/gui/farhelm-gui/src/launcher/view/shown_text.rs:75-80 exempts only newline and tab,
  and ~173 locks a prompt holding any other such character; launcher/view.rs sync_fields then makes the field read-only
  and replaces its text. Zero-width characters (crates/farhelm-proto/src/text.rs:86-119) lock it too, which includes
  those inside joined emoji. The helm also refuses a carriage return in a prompt
  (crates/farhelm-proto/src/launcher.rs:543-556). The template editor does the same (templates/editor.rs:~487-501,
  templates/fields.rs:~349). Only a Clear button is offered. Making a field read-only drops its undo history
  (components/text_input.rs, set read-only NOTE). Not verified: Which applications put Windows line endings on the
  clipboard on macOS and Linux. Not run. Bucket: `high`. High fits: it can lose a typed prompt, but only text in an
  unsent form.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix spec+code`. Rules
  to change: R-C4JRZ, R-FFS9P.
- Completion criteria: Turn Windows line endings into plain ones on paste, and keep a field the user is editing editable
  with hidden characters shown as codes; lock only a loaded value nobody has touched. Smallest shape: only the
  line-ending conversion. Decide with trailing-template-editor-paste-leaves-hidden-chars-unescaped.md. About 130 lines,
  tests included. The rule states the behavior.
- Execution: planned in `plans/queue/direct-composer-keys.md`

## dismissed-launch-notice-blocks-quick-launch.md

- Outcome: `fix spec+code`
- Assessment: A launch fails while you are doing something else, and you dismiss its notice. From then on the quick
  launch shortcut does nothing and gives no reason, because the failed launch is still waiting out of sight until you
  open the launcher yourself. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/main_view.rs: Dismiss only withdraws the notice. launcher/launch.rs:~1209 (come_back) keeps
  the form waiting for the user; launcher/entry.rs:87 makes quick launch unavailable while it does;
  templates/dispatch.rs (on_page) consumes the shortcut without a word. The module docs at launch.rs:~54 say the
  launcher stays on purpose. plans/queue/menus-act-on-what-you-chose.md PR 4 fixes part: "A dismissed Replace with,
  Restart with or Clone form does not keep quick launches or the Cmd+J list unavailable". A waiting New form, including
  a refused quick launch, still blocks them "whether or not its notice still shows". Bucket: `high`. High today. Once
  the plan lands the remainder is borderline other, since opening the launcher clears it.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix spec+code`. In their feedback on the council's
  opinion, which doesn't change the scope, they added: "The only reason not to fix any such things would be a
  rarity/consequence versus extreme complexity tradeoff." Rules to change: R-G2CDR, R-BSNBS, R-QC80N.
- Completion criteria: After the plan lands, make a quick launch pressed after Dismiss bring back the waiting form, or
  say why nothing happened. Alternative: let Dismiss drop the form, which loses its contents. About 70 lines, tests
  included. The rule states the behavior.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## waiting-template-overwrites-later-choices.md

- Outcome: `fix spec+code`
- Assessment: In the launcher you pick a template while the list of models is still loading, so nothing seems to happen.
  You then choose something else, such as Guarded. When the list arrives, the template is applied over your newer choice
  and can switch the session back to YOLO, where the agent works without asking. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. launcher/view.rs:1167-1185 (apply_batch) queues a template while
  the catalog is out, and read_catalog (505-532) applies every queued one to the draft as it then stands.
  waiting_batches is cleared only at 1759 (Launch), 3513 (a host wake) and view/save.rs:90, not by an edit. The stored
  mark only decides focus. R-TZDNA specifies the wait and its order among templates and says nothing of edits in
  between. R-DSP39 has a template act "exactly as hand edits would". The catalog read waits for the window's other
  ordered commands (R-17MA0), so the wait can be seconds. Not verified: Read from source, not run. How long the list
  usually takes was not measured; on an idle local app it should be too short to notice. Bucket: `high`. `high` is
  right. The switch back to YOLO is the point to flag: it would be `highest` if a visible but unnoticed permission
  change counts as a security problem.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix spec+code`. Rules
  to change: R-TZDNA.
- Completion criteria: Drop a waiting template when the user edits the form after picking it, with a short note saying
  so. Alternative: say "Applying … when models load" and hold the form's fields until then, which also settles the
  queued waiting-template-dropped-by-launch.md. About 80 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## fractional-scaling-refuses-links-at-edge.md

- Outcome: `fix code`
- Assessment: On a Linux desktop with display scaling such as 125%, you hover a link near the right edge of the
  terminal. Farhelm tells you to enlarge the window and hover again, although the link's full address is showing.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/layers.rs
  popover_origin keeps the link's popover inside the window, but placement then rounds its offset (~3034, ~3042), and
  the toolkit snaps to device pixels (vendor/gpui/src/window.rs:~6475). terminal/disclosure.rs:~195 (fits) compares
  strictly. Worked example at 1.25: the popover's right edge lands at 1179.2 against a limit of 1179, so it is refused.
  It concerns windows that draw their own frame, whose content is inset by a shadow and border
  (desktop/linux_title_bar.rs:126), such as GNOME on Wayland, while not maximized. R-7RPY1 requires the whole
  destination to be visible, which it is but for a fraction of a pixel. Not verified: Confirmed by arithmetic, not
  observed in a running app. Bucket: `high`. High is reasonable, borderline other: the link can still be opened after
  moving or maximizing the window.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Round the popover inward and clamp it on the device-pixel grid. Alternative: allow the fit check
  one device pixel of tolerance. About 55 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## held-escape-on-launcher-list-discards-draft.md

- Outcome: `fix code`
- Assessment: You are filling in the launcher with a list of folders or models open, and press Escape a little too long.
  The list closes, and then the launcher closes too, taking everything you had filled in. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/layers.rs:~1703-1714 (close_taking) arms
  the guard against repeats of the closing key only for submenus, not for the floating lists the launcher's fields open
  (launcher/view/field_list.rs). focus.rs:~348 (note_press) then lets the auto-repeat through, and dismiss_top
  (focus.rs:1034) closes the launcher (launcher/view.rs:~230-255). Existing guards cover other inner regions of the
  launcher, not this one. plans/queue's held-keys plan does not cover it, since focus never leaves the field. Not
  verified: Needs a platform that marks repeats, which macOS and Wayland do. Not run. Bucket: `high`. High fits: it
  loses a draft, which can be typed again, so not highest. What settles it: R-X7RG1: "Escape closes only the topmost
  layer, which may be a never-focus popover over it that closes alone (R-RWZ0K, R-NE0C2), one layer per press
  (R-RPNXY)". The maintainer's 2026-12-24 ruling: "a held key counts only where it was first pressed". The same fix was
  ordered for the launcher's other inner regions on 2026-11-25.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Arm the existing repeat guard when Escape closes a floating list, as is already done for
  submenus, with a test. About 30 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests
  and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings
  the item back to the maintainer.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## input-method-typing-not-counted-as-moving-on.md

- Outcome: `fix code`
- Assessment: You start a session and, while it launches, keep writing to another agent in Japanese, Chinese or Korean.
  When the launch finishes, Farhelm acts as if you had touched nothing, opens the new session and moves the keyboard
  there. The rest of your sentence goes to the wrong agent. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. Current main. The count behind "the user moved on" rises only in note_press (focus.rs:352) and
  note_click (386). On macOS a key an input method consumes becomes ImeConsumedKey and never a key-down
  (vendor/gpui_platform_macos/src/window.rs:3099-3104). GPUI hands that event no keystroke
  (vendor/gpui/src/window.rs:7289), and Farhelm's root listener uses it only to cancel a dictation modifier (focus.rs,
  root(), capture_ime_consumed_key). On Linux, Wayland commits longer than a byte and compositions go to handle_ime
  (wayland/client.rs:2358-2410), and X11 to handle_ime_commit/preedit (x11/client.rs). Consumers: launch results
  (launcher/launch.rs:355, 816, 1131), a new tab (terminal/set.rs:833) and every late dialog (layers.rs, open()).
  R-8E0C9: "Moving on means any key press or any click inside Farhelm"; its exclusions do not name input methods.
  Correction: Enter and other keys the input method hands back do count, so the exposure runs from pressing Launch to
  the first such key or click. Not verified: Not run on macOS or Linux. Where the system puts a composition still open
  when focus moves is not known. Bucket: `high`. `high` is right: moderate harm in common use for these users. Text
  reaching the wrong agent is not established as a loss.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: Count an input-method key in the existing root listener on macOS. For Linux, count composition
  and commits where the terminal and text fields receive them. Doing macOS alone first is a sensible smaller step, since
  only the Mac app ships. About 90 lines, tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## filter-change-waits-for-slow-commands.md

- Outcome: `fix spec+code`
- Assessment: You restart or replace a session on a slow host and then pick another host or a status such as Waiting
  above the session list. The filter shows your choice, but the list keeps its old rows until the first request answers,
  up to 20 seconds per queued request, with no sign that it is waiting. A session that starts waiting for you in that
  time makes no sound. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The helm runs a
  list query only when no ordered command is in flight (crates/farhelm-helm/src/ui_channel.rs, the loop in run(), about
  1035-1048), and the query is forced into that lane whatever the app asks (crates/farhelm-proto/src/ui_channel.rs,
  Lane::for_path). Restart, Replace, Launch, Rename and tab open or close are ordered
  (crates/gui/farhelm-gui/src/operations.rs:262-295); host replies are bounded at 20 s
  (crates/farhelm-helm/src/sessions.rs:3961). While the query is unanswered the listing has no view number
  (crates/gui/farhelm-gui/src/session_list/filters.rs:308), which the sounds treat as a view change. set_session_query
  touches only the query and its sort flag (ui_channel.rs:890-928), so I agree that it needs no order against other
  commands, only against other queries. Not verified: How long Restart or Replace usually takes; on a quick host the
  delay is not noticeable. Bucket: `high`. Borderline. other is reasonable (a bounded delay and at most a missed sound);
  high only if slow hosts are common.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix spec+code`. Rules to change: R-RQCY2, R-17MA0, R-1Y0Y3.
- Completion criteria: Give list queries their own order: run each as soon as the previous query is answered, beside
  other commands. The app and its helm match replies by position, so both sides change together. The cheaper shape keeps
  the order and shows that the list is loading. About 150 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## right-to-left-paragraph-lines-reversed.md

- Outcome: `fix code`
- Assessment: An agent replies in Hebrew or Arabic in Farhelm's chat view and a paragraph takes more than one line. The
  first line shows the end of the paragraph and the last line its beginning. The same happens to such text in dialogs,
  and copying it elsewhere is the only way to read it comfortably. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. host_text.rs (drawn_with_links) wraps each host value in a left-to-right isolate.
  vendor/gpui/src/text_system/line_layout.rs:373-466 walks glyphs left to right and cuts at widths, and its
  test_wrap_right_to_left_text pins that visual cut, so the piece drawn first holds the last words. The chat view draws
  its prose as HostSentence cells (direct_agent/view.rs:6519). The plan approvals-show-hidden-text states the same fact
  for approval cards: "Wrapped lines of a fully right-to-left text then stand in reverse order, which is the part left
  for before a Linux release." Not verified: macOS, the only platform with a released app, was not checked: the finding
  assumes that Apple's shaper returns glyphs left to right for a whole line too. Seeing it needs a rendering run.
  Bucket: `high`. `high` is right for anyone using these languages. If macOS turns out unaffected, `other` fits until
  Linux ships.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Break the text in reading order and shape each line by itself, in the vendored text layout (its
  own patch layer). Smaller alternative: extend the planned acceptance from approval cards to all wrapped text and fix
  every place at once before the Linux release. About 250 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## trash-recheck-disables-buttons-and-moves-focus.md

- Outcome: `fix code`
- Assessment: You delete something large from the Trash and keep the window open. Until the host has finished removing
  it, the other Delete buttons on every host switch off and on every few seconds, so a click can do nothing. If you work
  by keyboard, focus jumps from the button you were on to another one each time. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. A host that is removing is read again 3 seconds after each answer
  (trash.rs:86, 373-376). layout() includes whether each host is being read (trash/dialog.rs:395-408), so both the start
  and the end of an unchanged read count as rows moving and restart the pause (dialog.rs:366-385), which holds every
  entry on every host (dialog.rs:582-586). offered() draws an unavailable button disabled, except the one a closed
  question returns focus to (dialog.rs:529-536), and release_return_focus's own comment says disabling would move focus
  elsewhere. Sizes are measured for up to 2 seconds per read (farhelm-supervisor/src/checkout_trash.rs:31). Nothing is
  deleted without a press. Not verified: Not run. Where focus lands in a typical layout was not worked out. Bucket:
  `high`. `high` holds for keyboard users; for mouse users it is an annoyance, so `other` is arguable.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Stop counting a read in progress as rows moving, and keep the focused button focusable while it
  is unavailable, as is already done after a question. About 80 lines, tests included.
- Execution: planned in `plans/queue/trash-counts-and-warnings.md`

## take-over-question-loses-cancel-focus.md

- Outcome: `fix code`
- Assessment: You add a machine that another Farhelm manages, and Farhelm asks whether to take it over, with the
  keyboard on Cancel. If you click the question's text and then press Enter, Farhelm takes the machine and its sessions
  instead of cancelling. The question about discarding unsaved host settings does the same and drops your edits.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hosts/add.rs, ask_takeover (about
  606-664), builds its question with starts_on_cancel() and no keeps_focus_on_empty_click(). hosts/settings.rs,
  ask_discard (about 1229-1262), does the same. prompt.rs:330 defaults the flag to false, prompt.rs:1779 makes the
  confirming answer the main action, and layers.rs:815-824 says that a click on empty space or label text then focuses
  the dialog, where Enter presses that action (R-JM7S7). Siblings set the flag, for example hosts/remove.rs:317. R-K8WN2
  lists "the dialogs that share the host and Settings installer" and names its known gaps, without these two. Not
  verified: Focus behavior was read, not run. That these two questions belong to "the dialogs that share the host and
  Settings installer" is a reading of the rule, though the sibling code reads it the same way. Bucket: `high`. `high` is
  defensible. The other Farhelm can take the machine back, but a take-over of this computer's own host also removes
  credentials delivered there.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Set the same keep-focus option on both questions as their siblings do, and extend the existing
  take-over test with a click on the text followed by Enter. About 35 lines, tests included.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## connection-screens-silent-to-screen-readers.md

- Outcome: `fix code`
- Assessment: You use Farhelm with a screen reader and it loses its connection, or another window takes over. The screen
  explaining this is not announced, so you find an empty window or a lone Retry button. Notices about a lost connection
  or a failed launch are silent too. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/main_view.rs:~508-514 draws the message as a plain string in an element with no id. The
  lost-connection banner and the launch notices pass plain strings to the banner (components/banner.rs:80), as does the
  newer notice about failing to turn off upgrade highlights, which the finding does not list. The toolkit exposes text
  only for its own text element with an id (vendor/gpui/src/elements/text.rs:~183, element.rs:461-480). Other notices,
  such as the failed voice input one, already use the exposed form. Not verified: No live screen reader was run. Bucket:
  `high`. High fits: it blocks understanding entirely for the people affected, and loses no data. What settles it:
  R-R6TZG: "All consent, warning and status text shown in the desktop app is exposed to assistive technology". R-R42A3's
  list of known gaps does not include these screens and says drift is fixed toward the rule.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Draw these screens' and notices' text with the exposed text element other notices already use,
  and test that each is readable. About 80 lines, tests included. Size gate: if the diff goes over about 100 lines
  (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution
  blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## sign-in-button-silent-during-launch.md

- Outcome: `fix code`
- Assessment: One of your hosts needs you to sign in again, and the sidebar shows a Sign in button. If a session is
  being started anywhere, which can take minutes for a new sandbox, pressing the button does nothing and gives no
  reason. It works if you press it again later. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. The button's click calls the host retry and ignores a false answer (sign_in.rs:549-559). During any launch
  the retry returns false after writing its reason to a line drawn only in the Hosts panel (hosts/remedies.rs:226-237),
  which is not shown while the session list is. The Update button beside it is drawn busy with an explanation for this
  very reason (session_list/attention.rs:34-41, 961-984); the sign-in branch passes no launch state
  (attention.rs:993-1000). A host with other work running gives the same silence, logged only at debug level
  (remedies.rs:271-274). Not verified: Not run. Bucket: `high`. Borderline; `other` is reasonable, since pressing again
  later works and an earlier triage discarded it.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Draw Sign in unavailable with "Wait for the pending launch to finish", as Update is.
  Alternatively let sign-in run during a launch, since a host that needs sign-in has no connection to lose; that would
  change the exclusion rule. About 60 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## danger-banner-and-alerts-not-announced.md

- Outcome: `fix code`
- Assessment: You use a screen reader. When switching agents makes permissions riskier, when a launch is refused or
  takes long, or when an attachment fails, Farhelm shows a message but nothing is spoken. The warning about riskier
  permissions is gone after about eight seconds, so you can miss it entirely. Confirmed. Checked on main (`230cbcdb1`)
  by reading the code, not reproduced. The only two places that ask for an announcement are
  launcher/view/checkout.rs:1037 and session_pane/trust_band.rs:447. The four surfaces have only a role:
  launcher/view/escalation.rs:211-219, refusal_alert (launcher/view.rs:3415-3425), launcher/pill.rs:232-236 and
  terminal/attachments.rs:421. In the pinned libraries, accesskit_consumer 0.38.0 node.rs:889 defaults live to Off,
  accesskit_macos 0.26.3 event.rs:236 and 298 announce only a node with a value and live on, and accesskit_atspi_common
  0.19.1 adapter.rs:72 only one that is not off. The tests check the role alone. A 2026-11-21 entry
  (attachment-failure-announcement-unresolved.md) counted the role as enough, before this was understood. Not verified:
  The silence was not heard with a real screen reader. Bucket: `high`. `high` is right for screen-reader users, since
  the permission warning disappears by itself. The estimate sits at the 100-line gate for clearly-settled items. What
  settles it: R-2456G: the danger banner "is announced to screen readers". R-Q8HQG: the alert "is announced to assistive
  technology". R-E733N: "Assistive technology gets one polite announcement when the status appears". R-2ZY9Q: "it is a
  live status, so a screen reader announces a failure as it arrives". The maintainer's ledger settled the same defect in
  the trust band this way on 2026-11-24 (antigravity-trust-hint-omits-live-announcement.md, clearly settled), and its
  fix is the pattern to copy.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Put each message's words on a live label, as the trust band already does: assertive for the
  danger banner, polite for the others, with the ticking seconds kept outside. Have the tests check the live setting
  instead of the role. About 100 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests
  and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings
  the item back to the maintainer.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## session-click-redirects-pending-quick-launch.md

- Outcome: `fix code`
- Assessment: You press a template shortcut whose template names no folder, and Farhelm briefly looks up the folder you
  last used on that host. If you open another session on that host in the meantime, just to look at it, the new agent
  starts in that session's folder instead. Nothing is shown before it starts. Confirmed. Checked on main (`230cbcdb1`)
  by reading the code, not reproduced. launcher/view/history.rs, settle_folder_default (about 352-386), reads the
  session open at that moment and prefers its folder over the history, except while a suspended host is being woken. Its
  comment gives the principle: "Later navigation can move focus, but cannot change the launch's working directory."
  history_settled_for_quick_launch (launcher/view.rs:440-458) runs it again when the lookup answers. The waking case has
  a test (templates/dispatch_tests.rs:916). The wait happens only when no session on the target host was open at the
  press (launcher/entry.rs:590-613). apply_from_store (templates/dispatch.rs, about 566) reads the open session late
  too. R-FB2G4 and R-JAC03 do not say which moment counts. Not verified: Read from source, not run. How long the lookup
  takes on a slow host was not measured. Bucket: `high`. `high` is right given that nothing is shown before an agent
  starts. The earlier discard of a near twin speaks for `other`.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: Remember which session was open at the press and use that for a launch still out of sight, as the
  waking case already does. An open New dialog can keep following the open session, since it shows the folder. About 60
  lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## zshenv-path-breaks-proxyjump-sign-in.md

- Outcome: `fix code`
- Assessment: You reach a machine through a jump host in your SSH settings, and your zsh startup file sets the program
  search path outright instead of adding to it. SSH in a terminal works, but Farhelm can never connect to or set up that
  machine. The error doesn't point at the cause. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. Sign-in runs ssh under the bare name farhelm-ssh-jump, found only through a private folder put first on
  PATH (crates/farhelm-helm/src/ssh_sign_in.rs:219-250). The code's comments state both premises: OpenSSH builds the
  jump command from that name, and it runs through the user's shell (crates/farhelm-helm/src/ssh/tailscale.rs,
  documentation of proxy_option). The failure before any question is an ordinary failed attempt and returns before the
  plain connection is tried (crates/farhelm-helm/src/manager.rs:5648-5700). No test covers the jump helper. Not
  verified: Not run. zsh reading ~/.zshenv for `-c` commands and OpenSSH's use of its own name for jump hosts are well
  known, but were not executed here. Whether ssh hides the 'command not found' line. Bucket: `high`. `high` is right
  under 'severe rare failures'; `other` is defensible because the setup is unusual.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: Don't depend on the search path: pass the helper's absolute path as ssh's own name when that path
  needs no quoting, and fall back to plain `ssh` otherwise. Add a test with a shell that resets PATH. About 70 lines,
  tests included.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## tailscale-ssh-browser-check-link-hidden.md

- Outcome: `fix spec+code`
- Assessment: You add a machine that uses Tailscale's own SSH, and Tailscale wants you to confirm in the browser first.
  In a terminal you would see a link and open it. Farhelm shows only that it is connecting, gives up after 20 seconds,
  puts the link inside the error text, and starts over with a new link. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. Only askpass requests become questions; ssh's other output goes to a private tail
  (crates/farhelm-helm/src/ssh_sign_in.rs:561-600, 699-725). With no question the attempt ends at the deadline
  (ssh_sign_in.rs:703, 794-806), 20 s for sessions (crates/farhelm-helm/src/manager.rs:205). A live connection never
  shows that output (R-SGMFC). Tailscale hosts must advertise SSH host keys, which ordinary SSH servers there may not
  (R-FQ3VN), so Tailscale's own SSH is the typical case. Neither the hosts rules nor the docs mention the check. Not
  verified: Tailscale's side, from general knowledge only: it prints the link and waits, its default access policy asks
  for this check on your own devices, and a completed check lasts for some hours. If so, this is ordinary rather than
  occasional. Whether finishing the check after Farhelm gave up lets the next try through. Bucket: `high`. `high` is
  right, and it may be one of the more common problems in this batch if Tailscale's default policy asks for the check.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix spec+code`. Rules to change: R-REZPK, R-SGMFC.
- Completion criteria: Recognize Tailscale's link while ssh waits, show it as a notice like the existing security-key
  one, and allow the longer question time. Smaller: say in the timeout message that Tailscale wants a browser check, and
  show the link clearly. About 180 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## mac-sessions-lack-utf-locale.md

- Outcome: `fix spec+code`
- Assessment: You open the Farhelm app from the Dock on a Mac and list a folder whose file names contain accents or
  Japanese. Unless your shell's startup files set a language, tools like ls, less or git can show codes or question
  marks. The same commands look right in Apple's Terminal and usually over SSH. Partly correct. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. Farhelm supplies no language setting on either Mac route. The
  remote job sets only PATH (crates/farhelm-helm/src/provisioning/macos.rs:93-94), and a session's environment is the
  supervisor's plus terminal variables, SHELL, PWD and PATH (host_child_env,
  crates/farhelm-supervisor/src/service/core/host_launch.rs:136-165). A search for LANG and LC_ variables in the shipped
  crates found none for sessions. R-06JRG names it: a session behaves as if the user had SSHed in, "PATH, rc-file
  variables, locale", and none of its listed exceptions covers locale. The visible effect is the unproven part. Not
  verified: That macOS gives neither the app nor a background job a language setting, and that Apple's stock startup
  files set none. This is widely known, and other terminal apps set one themselves for this reason, but it was not
  checked on a Mac. One `locale` command in a Farhelm tab would settle it. Many agents and newer Python versions use
  UTF-8 regardless. Bucket: `high`. `high` is right if a check on a Mac confirms it, otherwise `other`.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec+code`. Rules to change: R-C1KZ2.
- Completion criteria: On a Mac, give sessions a UTF-8 default when none of the language variables is set, before the
  user's startup files run so that those still win. Test the composed environment. Check first on a Mac. About 45 lines,
  tests included. The rule states the behavior.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## tailscale-setup-reresolves-peer-each-step.md

- Outcome: `fix code`
- Assessment: You confirm setting up or updating a machine you reach by its Tailscale name. If that name moves to
  another of your machines while the setup runs, the remaining steps happen there. Farhelm is then installed on a
  machine you didn't choose. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Every setup
  command resolves the name again unless access was prepared (crates/farhelm-helm/src/provisioning/backend.rs:1090-1113;
  access.rs:285-305). Only Uninstall prepares it (provisioning/service.rs:2355-2390). A switch between upload and
  install fails on the missing temporary file; a switch before the upload isn't noticed. A changed identity fails at the
  final attach, but only for a host that had one recorded. Not verified: Whether Tailscale names change hands within the
  minutes a run takes. No loss of sessions or data on the other machine was established. Bucket: `high`. `other` fits
  better given how unlikely it is and that nothing is lost; the wrong-machine install is what put it in `high`.
- Decision: One question settled 25 findings: "Can these very rare cases stay as they are, although the result would
  matter?" The maintainer chose "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" on
  2026-12-24: Fixes the cases where Farhelm acts on a machine or service it didn't check, weakens an approval, leaves an
  agent running unseen, or loses your words or a control you need. Leaves lost notices after a double failure, very
  narrow moments, and what you accepted before. Retry on a failed sandbox deletion is among the 13; you called it
  harmless twice in November. For this finding that means `fix code`.
- Completion criteria: Resolve the machine once at confirmation and use it for every step, reusing what Uninstall does.
  About 130 lines, tests included.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## older-protocol-host-hides-other-owner.md

- Outcome: `fix code`
- Assessment: Two of your computers run Farhelm, and one of them manages a remote machine. The other, newer one also
  lists that machine. Because the versions differ too much to talk, the newer one can't see who manages it and updates
  it on its own. The first computer is then locked out of the machine until you update it too. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. On a protocol difference the supervisor answers before it
  looks at ownership (crates/farhelm-supervisor/src/service/connection.rs:179-201), and the version mismatch carries no
  owner (crates/farhelm-proto/src/io.rs:562). require_update_trusted and known_owner_refusal allow that state
  (crates/farhelm-helm/src/provisioning/service.rs:3666-3757). Automatic updates treat an older protocol as eligible
  (automatic.rs:173-184). Add host registers such a machine without the Take over question (service.rs:1336-1372). Not
  verified: Not run. For a host that was already known to belong to another Farhelm, that the first connection after an
  app update settles as a version mismatch. Bucket: `high`. `other` fits better: Farhelm is designed for one owner per
  host, and nothing is lost. It is not a security issue by R-QEC6R.
- Decision: One question settled 25 findings: "Can these very rare cases stay as they are, although the result would
  matter?" The maintainer chose "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" on
  2026-12-24: Fixes the cases where Farhelm acts on a machine or service it didn't check, weakens an approval, leaves an
  agent running unseen, or loses your words or a control you need. Leaves lost notices after a double failure, very
  narrow moments, and what you accepted before. Retry on a failed sandbox deletion is among the 13; you called it
  harmless twice in November. For this finding that means `fix code`.
- Completion criteria: Never update automatically a host that this Farhelm has never connected to, and remember on the
  host entry that another Farhelm manages it. Also reporting the owner across protocol versions, which only helps with
  later releases, is part of the estimate. About 140 lines, tests included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## update-installs-on-unverified-silent-host.md

- Outcome: `fix spec`
- Assessment: You press Update for a host where Farhelm isn't answering, and its address now leads to a different
  machine. Farhelm installs itself there without saying that it couldn't recognize the machine. Only at the end does it
  fail and explain that this is not the host it knew. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. With no answering supervisor, planning goes on with the original target
  (crates/farhelm-helm/src/provisioning/service.rs:2077), and confirmation re-inspects only a Mac
  (service.rs:3507-3545). Neither compares an identity, while the answering arms do. What limits it: the user's normal
  SSH host-key check, only Farhelm's own files are written, and the final attach fails on a different identity. Not
  verified: Not run. Bucket: `high`. `other` fits better: SSH normally stops an unknown machine, and only Farhelm's own
  files are added.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-0AYHN.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in the
  rules that Update of a host where nothing answers acts on whatever machine the entry reaches, with the bounds R-0AYHN
  already lists. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## slow-host-check-stalls-other-actions.md

- Outcome: `fix code`
- Assessment: You check, update or remove a host whose network has gone bad. While Farhelm waits for it, for up to about
  20 seconds, restarts, renames and new tabs on your other, healthy hosts wait too. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/operations.rs:262-295 sends host probe,
  update, uninstall and remove on the same ordered lane as restart, tab open and rename.
  crates/farhelm-helm/src/ui_channel.rs:1034-1046 runs one ordered command at a time. The planning reply is bounded at
  20 seconds (provisioning/http.rs:396; HOST_REPLY_BOUND, sessions.rs:3961). ssh_sign_in.rs:145 checks only that a local
  connection exists, not that it works. Updating all hosts sends one per host (hosts/update.rs, start_all), so waits can
  add up. R-AHFM9 says actions "never wait on any provisioning run or probe". Not verified: How long a dead network
  keeps passing the local check, and how often this happens. Bucket: `high`. High fits: several seconds of stall across
  healthy hosts, but nothing lost.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Send host planning requests outside the shared order, keeping order per host and for the settings
  they depend on. Alternatives: answer at once and push the plan later, or order by host in the helm. The finding lists
  four ordering hazards to handle. Narrow the TODO entry in the same change. About 280 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## replace-with-says-not-launched-after-create.md

- Outcome: `fix spec+code`
- Assessment: You use "Replace with…" on a session. The new session starts, but the old one can't be removed, for
  example because a terminal tab was opened in it meanwhile. Farhelm says "Not launched.", or that the session didn't
  start, and pressing Launch again starts yet another agent in the same folder. Confirmed. Checked on main (`230cbcdb1`)
  by reading the code, not reproduced. farhelm-helm/src/sessions.rs, finish_replacement (5275-5385), answers a failed
  removal, or a failed copy of group, pin or mute (5294-5299), with an Internal error that names the created session and
  carries no marker. launcher/launch.rs (Refused arm, about 860-893) treats only a 504 as possibly started and sets
  complete false. launcher/view.rs (3127-3177) puts "Not launched." before the helm's words, and refused() posts
  Notice::LaunchNotStarted, "Session didn't start" (notices.rs:71). So the alert contradicts itself: "Not launched.
  created replacement session …". R-FZD2N and R-WBB7X require Replace's own reporting, while R-Q8HQG puts the lead on
  every refused launch. Not verified: Read from source, not run. Bucket: `high`. `high` is right: rare, but the wrong
  statement leads to a duplicate agent.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-Q8HQG.
- Completion criteria: Have the helm mark a reply after which the new session exists, and have the launcher show the
  helm's words without the lead, with a notice saying that the new session started but the old one remains. Settle
  launch-lost-host-answer-says-not-launched.md in the same change. About 110 lines, tests included. The rule states the
  behavior. Fix these together. (With `launch-lost-host-answer-says-not-launched.md`.)
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## launch-lost-host-answer-says-not-launched.md

- Outcome: `fix spec+code`
- Assessment: You press Launch and the connection to the host drops before it answers, because of sleep or a network
  change. Farhelm says "Not launched.", but the host may already be starting the session. Pressing Launch again once it
  is back can start a second agent on the same prompt in the same folder. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. farhelm-helm/src/client.rs:3088 returns SentUnanswered, whose doc (412-416) says
  that the supervisor "may have performed the request". error_kind (lib.rs:1765) has no case for it, so http_error
  (1885) answers an unmarked 500. launcher/launch.rs (about 864-866) allows for a possible start only on a 504, so
  view.rs adds "Not launched." and the notice says that the session didn't start. HelmMarker::CreateUnaccepted's own doc
  says that its absence "means the create may still happen" (ui_channel.rs:259-261). The agent route already reports it
  as unknown (agent_requests.rs:1118). R-QH0VN: "never treat uncertain/partial attempts as settled". Not verified: Read
  from source, not run. Whether the host finished the launch depends on when the link broke. Bucket: `high`. `high` is
  right: an ordinary trigger, and the message steers the user into a duplicate agent.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-Q8HQG.
- Completion criteria: Answer a launch whose reply was lost after sending the way the helm's timeout is answered (the
  same status, or a new marker), so that the launcher uses its existing "may still start" words and notice. About 70
  lines, tests included. The rule states the behavior. Fix these together. (With
  `replace-with-says-not-launched-after-create.md`.)
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## one-failed-poll-discards-snapshot-build.md

- Outcome: `fix code`
- Assessment: You build a sandbox recipe, which can take many minutes and is billed. If a single status check to
  Tensorlake fails near the end, for example because of a brief network drop, Farhelm reports the build as failed and
  deletes the build machine and its snapshot. You have to pay and wait for the whole build again; the previous version
  of the recipe keeps working. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. All four
  waits turn any error into a failed step: wait_running (crates/farhelm-helm/src/tensorlake/build.rs:1060-1068),
  take_snapshot (1173-1178), and the preparer's Starting and Snapshotting loops (about 1831-1835 and 1886-1890). Each
  has its own deadline and polls a known ID, so retrying a read is safe. The neighbouring connect step retries 'could
  not reach it' within its window (1100-1122). The HTTP client never retries (R-1T7K3). R-B0VDK only bounds the polling,
  and R-ZT96Z deletes the builder only for a failed build. Not verified: How often Tensorlake status checks fail in
  practice. Bucket: `high`. high is right: a moderate cost from an ordinary network blip, with no user work lost.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: In these waits, treat a connection error, a server error or rate limiting as 'not known yet' and
  keep polling until the existing deadline, reporting the last error if it passes; fail at once for a rejected key, a
  missing resource or a refused request. One shared helper also serves the queued
  one-failed-poll-aborts-sandbox-start.md and one-failed-poll-reports-resume-failed.md. About 120 lines, tests included.
  Use one shared helper that tolerates a failed poll. (With `one-failed-poll-aborts-sandbox-start.md`,
  `one-failed-poll-reports-resume-failed.md`.)
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## replaced-tensorlake-key-forgets-live-sandboxes.md

- Outcome: `fix spec+code`
- Assessment: You have sandboxes and then save an API key that belongs to a different Tensorlake account or project. If
  Tensorlake answers 'not found' for the old sandboxes, Farhelm tells you they were deleted elsewhere and suggests
  deleting the entries. Delete then reports success, while the sandbox with your files and agents keeps running and
  billing in the old account, and Farhelm no longer shows it. Partly correct. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. delete_binding uses whatever key is saved now and counts 'not found' as deleted for the
  terminate, the wait and the snapshots (crates/farhelm-helm/src/tensorlake/hosts.rs:613-705, 747-750). The host's
  status text for the same answer says it was deleted outside Farhelm and to delete the host (hosts.rs:115-120).
  Builder, preparer and retired-snapshot cleanup do the same (tensorlake/build.rs:1236-1331). Saving a key has no check
  against existing sandboxes (tensorlake/config.rs:56-82), and neither the host row nor the recipe records which key
  made it. Leftover cleanup already guards against exactly this: 'A missing sandbox under another key says nothing about
  whether the original account's snapshots are gone' (tensorlake/orphans.rs:44-60). A pending create older than 15
  minutes is looked up by name, so it is forgotten under a new account without the unverified premise. Confirmed as code
  behaviour; the main consequence rests on the premise below. Not verified: That Tensorlake answers 404, not 401 or 403,
  for a sandbox ID of another project. With 401 or 403 the entry stays and nothing goes wrong. One read-only request
  with a second project's key would settle it. Bucket: `high`. Looks like highest if Tensorlake answers 404 for another
  project's sandbox. high is right only while that is unverified; settle it with one request before triage if possible.
- Decision: One question settled 16 findings: "Should Farhelm close the remaining gaps where something of yours is lost,
  exposed, left running or left billing?" The maintainer chose "Close them all, and remember which key each sandbox
  belongs to" on 2026-12-24: “Not found” counts as deleted only under a key that is known to reach the sandbox, build or
  snapshot. Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and
  asks first. If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money. The size is a rough guess. For this finding that means `fix spec+code`. Rules to change: R-ZSN74, R-PEHDG,
  R-2665F, R-BPR6W, R-QAZZH.
- Completion criteria: Remember which key each sandbox, unfinished build and snapshot belongs to. “Not found” counts as
  deleted only under a key that is known to reach it, also in the automatic retries and the lookup by name of an
  unconfirmed creation. Check existing ones once with the saved key and record the key if it reaches them, which also
  covers a new key for the same account. Saving a key that can't see some of them names those and asks first. When no
  key can confirm a deletion, offer to forget the entry after a warning that it may still exist and cost money; never
  forget one unasked. About 300 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## recipe-cleanup-misses-late-snapshot.md

- Outcome: `fix code`
- Assessment: You delete a recipe, or retry a build that was interrupted, while its leftover build machine happens to be
  suspending. Farhelm can report the cleanup as done while Tensorlake is still writing a snapshot of that machine. The
  snapshot then stays in your Tensorlake account and is billed, and no Farhelm screen shows it. Partly correct. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. sweep_owned_sandbox_with_limit terminates, lists the
  snapshots at once, deletes the matches and then clears the recorded owner
  (crates/farhelm-helm/src/tensorlake/build.rs:1228-1288). Host removal waits for termination first
  (tensorlake/hosts.rs:679, helper at 736-770), and R-PEHDG gives the reason: 'so a snapshot a suspend was still writing
  exists before the sweep'. Leftover cleanup waits too (R-BY75T). So the missing wait is confirmed. The harm needs the
  build machine to be suspending at that moment, which happens once, 15 minutes after it goes idle, or a snapshot
  request cancelled before it was answered. Not verified: Whether Tensorlake can list a snapshot only after it has
  accepted the terminate. The rules for hosts assume it; nobody recorded seeing it. Bucket: `high`. other fits better on
  likelihood and size of harm (one small unseen snapshot); high is defensible because the bill continues without any
  sign.
- Decision: One question settled 16 findings: "Should Farhelm close the remaining gaps where something of yours is lost,
  exposed, left running or left billing?" The maintainer chose "Close them all, and remember which key each sandbox
  belongs to" on 2026-12-24: “Not found” counts as deleted only under a key that is known to reach the sandbox, build or
  snapshot. Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and
  asks first. If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money. The size is a rough guess. For this finding that means `fix code`.
- Completion criteria: Call the existing wait-until-terminated helper between terminate and listing, inside the sweep's
  own time limit, and keep the build machine recorded if it does not finish, so the next cleanup tries again. About 60
  lines, tests included.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## echoed-prompt-lost-at-supervisor-stop.md

- Outcome: `fix spec+code`
- Assessment: You send a message to a chat-view agent at the moment Farhelm's background service on that host stops, for
  example during an update. The message appears in the conversation, but after the service returns it is missing and was
  never sent to the agent. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:3284-3322: input is applied and published to viewers at once,
  before it is saved. The serving loop checks for closing at its top, before the flush that saves and then sends.
  sync_viewers (3589-3603) holds back only removals and /clear openings until they are saved. R-4TAK1 accepts that an
  unsaved input change can be lost, but the reason it gives ("viewers were never shown such a removal") covers removals,
  not a new message. R-ATSYP says the queue outlives supervisor restarts. Not verified: I did not re-read how the
  desktop app settles a message in flight when the connection drops (crates/gui/farhelm-gui/src/direct_agent/view.rs),
  so whether the text can be recalled there is not confirmed. The timing window was not measured. Bucket: `high`. `high`
  is right: typed text can be lost, but only within a very short window.
- Decision: One question settled 16 findings: "Should Farhelm close the remaining gaps where something of yours is lost,
  exposed, left running or left billing?" The maintainer chose "Close them all, and remember which key each sandbox
  belongs to" on 2026-12-24: “Not found” counts as deleted only under a key that is known to reach the sandbox, build or
  snapshot. Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and
  asks first. If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money. The size is a rough guess. For this finding that means `fix spec+code`. Rules to change: R-4TAK1.
- Completion criteria: (a) Save accepted input one last time on an orderly stop, and state the remaining crash case in
  the rule. (b) Show a message only once it is saved, which also covers crashes but delays every message slightly. About
  100 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## wide-keycap-past-cap-breaks-terminal-view.md

- Outcome: `fix code`
- Assessment: A program fills a terminal with an enormous amount of links, combined characters or colored underlines,
  then prints a boxed-number emoji. Farhelm can no longer show that terminal: it reconnects about twice a second and
  fails each time, even after a restart. The program keeps running, but you cannot use it until that character is gone.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The emulator widens the cell even when
  its storage limit drops the emoji's marks (vendor/alacritty_terminal/src/term/mod.rs:1165-1242), and digits qualify
  through emoji_variation_base (1408-1433). row_from_cells then emits one plain character with width 2
  (crates/farhelm-supervisor/src/grid_output.rs:229-247, 277-289), which Run::validate refuses
  (crates/farhelm-proto/src/grid.rs:825-833), and the send ends the attachment (service/grid_stream.rs:827-830). That
  detach is one the client always retries (farhelm-helm-client/src/terminal.rs:597-610).
  hostile_text_packs_into_messages_a_client_accepts (grid_output/tests.rs:663) promises this cannot happen but has no
  such cell. The limit is 64 MiB of extras in one terminal, roughly 400,000 decorated cells by the reviewer's count. Not
  verified: Not run. That the retry delay starts over at half a second each time, and that a restart restores the same
  cell, were taken from the finding and not re-traced. Bucket: `high`. `high` is right: severe and rare. Not `highest`:
  the program keeps running and nothing is lost.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Never send a single plain character as two columns wide: send it one wide and leave the next
  column blank. Extend the hostile-text test with this case. The endless fast retry could be handled separately. About
  40 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## app-started-in-session-dies-with-it.md

- Outcome: `fix spec+code`
- Assessment: On a Mac, an agent or you start the Farhelm app from a terminal inside a Farhelm session, for example
  after an update. Later you stop or delete that session. Farhelm's background service can then be stopped along with
  it, or left frozen, so no session on the Mac can be managed until you end the service by hand. Partly correct. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. The desktop's supervisor launch removes five variables, not
  the three session markers (crates/farhelm-desktop/src/lib.rs:1407-1440), while the systemd unit
  (crates/farhelm-helm/units/farhelm-supervisor.service.in) and the remote Mac's job
  (crates/farhelm-helm/src/provisioning/macos.rs:69-82) strip them. The sweep has no exclusion for its own process
  (crates/farhelm-supervisor/src/service/sweep.rs:716-790), and sends SIGTERM, then SIGSTOP to what is left
  (sweep.rs:1177-1251). Narrowed: a supervisor is started from that environment only when none answers or the app
  replaces its own (lib.rs:963-977). On the installation that owns the session that means running the app's program
  directly after an update or rebuild. On Linux the app would also sit in the session's own systemd scope, so removing
  variables alone may not protect it there. Not verified: Whether macOS `open` passes on the caller's environment. That
  the service ends up frozen rather than stopped, which needs its orderly stop to outlast the grace period. Bucket:
  `high`. `other` fits better: mostly people working on Farhelm start it that way, and sessions' own work survives.
- Decision: One question settled 16 findings: "Should Farhelm close the remaining gaps where something of yours is lost,
  exposed, left running or left billing?" The maintainer chose "Close them all, and remember which key each sandbox
  belongs to" on 2026-12-24: “Not found” counts as deleted only under a key that is known to reach the sandbox, build or
  snapshot. Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and
  asks first. If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money. The size is a rough guess. For this finding that means `fix spec+code`. Rules to change: R-FF6BP.
- Completion criteria: Remove the session's marker, token and socket variables when the app starts its background
  service, as the other two start routes do, with a test of the composed environment. Name the app's route in R-FF6BP.
  About 30 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## output-after-gap-swallowed-by-cut-sequence.md

- Outcome: `fix code`
- Assessment: A program in a terminal prints so much that Farhelm has to skip some of it. If the skip falls in the
  middle of a hidden control message, such as one setting the window title, the plain text printed afterwards does not
  appear until another control code comes along. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. crates/farhelm-supervisor/src/hosts/terminal.rs:4031-4068 (on_gap) marks the gap and asks for a redraw but
  never resets the terminal parser. vendor/vte/src/lib.rs:448-475 keeps collecting a title-style sequence until BEL,
  CAN, SUB or ESC. The redraw request (terminal.rs:3989-4010) makes full-screen programs repaint, so they recover
  quickly; plain output does not. R-RVW58 says the terminal carries on "with the output kept after it". The accepted
  list in R-32BEC covers only effects of the lost output itself. Not verified: Not run. How often a gap falls inside
  such a sequence was not measured. Bucket: `high`. `other` is arguable, since it needs a gap at an exact spot and most
  programs soon send a code that ends it.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: At a gap, drop an unfinished control sequence without acting on it, and test with a title
  sequence cut by the gap. Sending CAN is not enough, because it acts on the partial title. If this needs a change in
  the vendored parser, its patch file changes too. About 70 lines, tests included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## trailing-r-pryfd-summary-omits-warning-fields.md

- Outcome: `fix spec`
- Assessment: When you attach more files than fit, the app correctly tells you how many were refused and how many places
  are left. Only the short written rule leaves those numbers out, so someone rebuilding that warning from it could drop
  them. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. CONTRACT/attachments.md, R-PRYFD:
  the summary says only `in-flight uploads` and `a visible warning`, while its detail requires the refused count and the
  free slots and counts items being checked or queued. The app does it:
  crates/gui/farhelm-gui/src/direct_agent/view.rs:5781,
  `{count} {files} couldn't be attached — only {available} of 32 attachment slots left.` Corrected: the finding's point
  about submission clearing the chips is not lost, it is in R-1S9PD's detail, which R-PRYFD points to. Bucket: `other`.
  `other` is right: the app already behaves correctly.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-PRYFD.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Name the
  refused count, the free slots and the checked or queued items in the summary line. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-grok-drift-wrapper-bypasses-version-gate.md

- Outcome: `fix code`
- Assessment: Before starting Grok, Farhelm asks it for its version and refuses anything it does not recognize. If a new
  Grok release changes how it prints its version, every ordinary Grok launch would be refused, while the maintainer's
  live Grok checks would all pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Farhelm
  checks the version only when the launch has no wrapper (requires_grok_build,
  crates/farhelm-supervisor/src/launch.rs:2215-2218; R-XQKAZ). compile_drift_launch always adds one for Grok, to set its
  private folder (crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs). Farhelm accepts a single line of normal
  output within 5 seconds (is_grok_build_2 and grok_version_output), while the runner's own probe reads the first line,
  mixes in error output (scripts/harness_upgrades.py:107-119) and allows more time. The function names and lines in the
  finding have moved. Today ten categories have a Grok case, not eight. Bucket: `other`. `other` is right: the harm
  stays in opt-in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: In Grok's base case, run Farhelm's own version check against the installed program through a
  small test seam. Alternatively, make the runner's probe as strict as the product's. About 45 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## trailing-manifests-omit-grok-and-delete-consent.md

- Outcome: `fix spec`
- Assessment: Farhelm's maintainers use a tool that lists the rules to read before a change. It leaves out one rule
  about resuming old Grok sessions and some about deleting sessions, so a reviewer could miss them. Nothing is wrong in
  the app. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  farhelm-helm/src/session_list/CONTRACT.md:3-5 lacks harness-grok, sessions-restart and the launch dependency, while
  R-BW23J is there; spec-for --part harness-grok lists only the app's session_list. hosts/terminal/CONTRACT.md (R-NNGTQ)
  and service/core/host_handover/CONTRACT.md (R-6EKEX) lack sessions-delete. Correction: hosts/CONTRACT.md no longer
  holds R-NNGTQ, which moved to hosts/terminal, so its part of the finding has gone. The destructive-consent part is
  settled by implements_rules, as the finding's own narrowing says. Not verified: Whether spec-for check accepts the
  added entries was not tried. Bucket: `other`. other is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add
  harness-grok, sessions-restart and the launch dependency to the session list's rule file, and sessions-delete to the
  terminal and re-adoption ones; then run spec-for check. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-host-launch-manifest-omits-destructive-consent.md

- Outcome: `fix spec`
- Assessment: Restarting can end a running agent, so its code should lead reviewers to the rules on asking you first.
  One of those rules is still not linked directly, so a reviewer could overlook it. Partly correct. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. Mostly fixed: 402b93498 (2026-12-13, #5489) added
  `implements_rules = ["R-9BG71"]` to service/core/host_launch/CONTRACT.md, and `scripts/spec-for` on host_restart.rs
  now routes to CONTRACT/destructive-consent.md for that rule. Remaining: R-SBZ3E, which also governs this restart code,
  is not pinned. Bucket: `other`. `other` fits: it affects reviews, not the product.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add R-SBZ3E
  to the rules the module says it implements. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-fit-event-omits-json-envelope-headroom.md

- Outcome: `fix code`
- Assessment: An agent in the Farhelm interface shows a long stretch of thinking, or a notice, that is almost entirely
  unprintable characters. After Farhelm restarts, that part of the conversation is replaced by a line saying it could
  not be read. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. transcript.rs:263 uses
  MAX_EVENT_BYTES / 6 = 21845 for thoughts, prompts and notices (281-307), which leaves 2 bytes for the rest of the
  encoded event, while the reply arm subtracts it (269-273). 21845 bytes at six encoded bytes each are 131070, and the
  thought envelope of about 31 bytes puts the piece past 131072. restore_events then refuses such a piece
  (checkpoint.rs:664-670, cut_to_fit in transcript.rs:466-478) and puts the unreadable notice in its place. Notices and
  prompts are affected only from 21,838 bytes or so up to 21,845; longer ones are cut and their marker is not escaped.
  The test oversized_events_are_split_or_cut_to_fit (transcript.rs:1676) covers replies and tool events only. Not
  verified: Checked by arithmetic, not run. Bucket: `other`. other is right: display history of an extreme input. What
  settles it: R-PS4ZX (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): 'A single event is cut to fit its own
  bound, with one exception: a permission request is shown and held whole'. The code misses the bound for three event
  kinds, and the reply arm of the same function already shows the fix.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Subtract each kind's own encoded empty event before dividing by six, as the reply arm does, and
  extend the existing test to thoughts, notices and prompts. About 45 lines, tests included. Size gate: if the diff goes
  over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog
  fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## trailing-template-editor-paste-leaves-hidden-chars-unescaped.md

- Outcome: `fix code`
- Assessment: You paste text with invisible characters into a template field. A warning appears at once, but the field
  still shows the text as if it were clean, so you cannot see where the hidden characters are until you save or reopen
  the template. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. templates/editor.rs:487
  typed stores the text and redraws but does not call sync_inputs (713), which switches a field to its escaped,
  read-only form. Saving calls it only after the save was sent. The warning hint does appear at once, so this is not
  silent. Not verified: Whether the escaped form should also lock a field over ordinary joined emoji; that is a wording
  question for the maintainer. Bucket: `other`. `other` fits because the warning shows at once. It would be `highest`
  only if such text could be saved with no warning.
- Decision: One question settled 13 findings: "Should a question or approval always show everything you are agreeing
  to?" The maintainer chose "Fix all" on 2026-12-24: Every question and card shows the whole action and what it leads
  to, or says what it can't show. Where Farhelm no longer knows what was reported, it withdraws the request and says so.
  For this finding that means `fix code`.
- Completion criteria: Switch the field to its escaped form as soon as hidden characters arrive. The other shape does so
  only for pastes, or when leaving the field. About 40 lines, tests included.
- Execution: planned in `plans/queue/direct-composer-keys.md`

## trailing-r-1p2zg-contradicts-ended-direct-error-delete.md

- Outcome: `fix spec`
- Assessment: Nothing goes wrong in the app. A reader of the rules would think that deleting a failed session in a
  sandbox never includes stopping its agent, while the app and two other rules treat a failed session whose agent has
  ended like any other ended one. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-supervisor/src/service/sweep/CONTRACT.md, R-1P2ZG's last sentence says 'unless its row shows Error
  (R-KDK57)' without qualification, while the same rule's second paragraph has the qualifier 'while the listing does not
  show its agent ended', added by af0c42880. R-399SH, R-5939G and R-P529B say an Error whose agent ended carries no run
  check. service/handlers.rs (DeleteSessionOrSeal) maps a missing run check to an unconditional delete. Terminal agents'
  Errors never carry the run check either. Bucket: `other`. `other` is right: text only, and the stale text errs on the
  cautious side.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-1P2ZG.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Reword the
  clause to 'unless its row shows a directly integrated agent's Error whose agent is not shown as ended'. No code
  change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-discarded-refresh-sets-refresh-health-ok.md

- Outcome: `fix code`
- Assessment: Farhelm sometimes throws away a session list it just fetched because something changed meanwhile, yet
  still treats that computer's list as current. If the previous update had failed, marking a session read could hide
  work the user has not seen, and Suspend could skip its question about running sessions. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/manager.rs ~7111-7125 and ~7151-7172 return
  RefreshHealth::Ok together with discarded: true. session_mute.rs:56-65 (seen_mark_time) and
  crates/gui/farhelm-gui/src/session_list/environment.rs (the check behind Suspend) both trust that health. The
  invalidating counter is raised at manager.rs:2955 and 3051. The mark time only moves forward, so a wrongly dated mark
  is not corrected later. R-E3168 and R-0QQ0X both require the last refresh to have succeeded; neither mentions a
  discarded one. Not verified: How long the window lasts before the repeated refresh. It needs a failed refresh, then a
  discarded one, then a user action in between. Not executed. Bucket: `other`. 'other' fits: suspended processes resume,
  so no work is lost, and the timing is very narrow.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: When a refresh is discarded, keep the health that was published before it instead of reporting
  success. About 60 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## trailing-spec-for-since-omits-newly-routed-tag-on-escalation.md

- Outcome: `fix code`
- Assessment: Nobody using the app sees this. When a change makes an already listed rules file required reading, the
  reviewer's helper lists the file but does not mark it as newly required, so a repeat review could skip it. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. scripts/spec-for, resolve_diff_since: an escalated
  entry passes the guard at 3348 and is listed, but in the merge branch `pairs` is built only from new_reasons (3388)
  and the fallback at 3389 covers `is_remapped` only, not `is_escalated`. An escalation without a new reason therefore
  gets no newly-routed tag there. The path is still in the newly routed set. Not verified: Not reproduced by running the
  helper on a made-up change. Bucket: `other`. `other` is right: internal tooling, no product effect.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Let the fallback at line 3389 also apply to escalated entries, and add a test with an entry that
  goes from listed to must-read. About 35 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-spec-for-check12-exempts-frozen-spec-citations.md

- Outcome: `fix code`
- Assessment: Someone developing Farhelm cites a retired specification in one of a few exempted places. The checker that
  should flag it says nothing, so a reader may be sent to outdated rules. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. scripts/spec-for:4368-4405: at 4399 an exempt name is skipped whatever the path
  prefix, so citations under spec-lore/frozen are skipped too. The exemption table is at 412-449. Searches of the
  terminal host, deflake and docs directories found no such citation today. The finding's line numbers have moved.
  Bucket: `other`. The bucket fits, development tooling with no current case.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Apply the exemption only to citations without the frozen-directory prefix, and add a self-test
  case. About 15 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-spec-for-since-pinned-rules-merge-bugs.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. When a change is reviewed a second time after a small edit, the tool
  that lists the rules to read can leave out one that just became relevant, or a rule that was just deleted, or print
  the same reason twice. A reviewer could then approve a change without having looked at that rule. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. Read scripts/spec-for:3172-3223 (merge_entry), 3315-3400
  (newly-routed loop) and 2543-2645 (merge_base). (1) At 3383 the merge runs only for a higher tier or when the pin set
  grew against the earlier review; otherwise only reasons change (3386-3398), so an entry the interdiff inserted with a
  narrower pin set stays narrow. (2) merge_base keeps the text of pinned rules missing at head (2610-2625); merge_entry
  (3210-3217) does not. (3) When the pin set grew, the merge appends tagged copies next to the untagged reasons, which
  the comment at 3386 says it avoids; this part is cosmetic. The existing test (scripts/test-spec-for.py:5439) covers
  plain widening and none of the three. Correction: line numbers moved (3305 is now 3383); in case 1 the path is still
  reported as newly routed when a new routing reason exists, so the reviewer sees the file but too few of its rules. Not
  verified: Traced in source, not run on a fixture. Bucket: `other`. `other` is right: maintainer tooling, no user
  effect.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Widen the pinned set in the equal-tier branch too, tag reasons in place there, and share
  merge_base's code for rules missing at head. Best done together with the other two merge findings on the same
  function. About 90 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-spec-for-warnings-diff-skips-rev-check.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. If the maintainer or an agent gives the rule checker a file name or an
  option where a version is expected, it reports success and says that no warnings apply. Real warnings could be missed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. scripts/spec-for:3614-3640 passes the
  argument to git diff with no check and no `--`. Ran it read-only: `check --warnings --diff scripts/spec-for` and
  `--diff=--stat` both exit 0 with "377 other warnings name none of diff ... (no changed paths)"; `--diff website..HEAD`
  exits 2 with a git usage error. The output does say "no changed paths", which is a hint. The main `--diff` listing
  resolves revisions first (revision_tree) and is not affected. Not verified: The case of a real branch whose name
  matches a file; git's documented ambiguity error, not tried. Bucket: `other`. `other` is right: maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Resolve each revision before diffing and end the revision arguments with `--`, with one test for
  a path and one for an option. About 25 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-spec-for-warnings-diff-hides-check14-on-narrow.md

- Outcome: `fix code`
- Assessment: Nobody using the app sees this. When a change narrows which files a set of rules covers, the resulting
  warning is filtered out of the list the reviewer is told to rely on, so code could quietly end up without its rules.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. scripts/spec-for: the --diff filter at
  5677 keeps a warning only when it names a changed path (names_path, 5478). The check 14 warning (text at 5155) names
  the source file and the module but not the edited CONTRACT.md, so changing only the manifest hides it.
  .agents/spec-compliance-review.md:57 tells the lead reviewer to use this command. Not verified: Not reproduced by
  running the helper on a made-up change. Bucket: `other`. `other` is right: internal tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: For a changed module manifest, also match warnings that name its module directory, or put the
  manifest path in the warning text. Add a test. About 30 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-spec-for-since-keeps-stale-base-mapping-text.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. When a follow-up edit moves a file from one part of the project to
  another and also edits that part's description, the reviewer's printed summary can show the description as it was
  before the edit. The reviewer would be judging outdated text. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. scripts/spec-for:3182-3223: merge_entry replaces an existing entry only for a higher tier, so at
  equal tier it keeps the earlier entry's text and its "(base mapping)" label. The earlier entry can come from the
  previous revision's mapping (3231-3243, through merge_base at 2567), and the edited manifest is merged in afterwards
  at the same tier (3252-3262). The later loop also changes only reasons at equal tier (3383-3398). The label is printed
  (render_summaries_listing), so the text is marked as old, but nothing shows the new one. Not verified: Traced in
  source, not run on a fixture. Bucket: `other`. `other` is right: maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: At equal tier, let an entry from the current revision replace one from the older mapping, keeping
  merged reasons and pinned rules. Add one follow-up test. About 45 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-service-core-manifest-omits-agent-credentials.md

- Outcome: `fix spec`
- Assessment: No effect on users today. Someone changing the code that passes agent credentials into a launch is not
  pointed at the rules about credentials, so a later change could break one unnoticed. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. SHARED/agent-credentials.md:2 does not list the supervisor's
  service/core among its participants, and service/core/CONTRACT.md:4 does not list the environment credentials part. I
  ran scripts/spec-for on service/core.rs and neither appears. core.rs passes the credential endpoint into launches
  (core.rs:16165-16180, 16244, 16340). Bucket: `other`. other is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  module to the participants and the part to its manifest. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-5366-manifests-omit-direct-depends-edges.md

- Outcome: `fix spec`
- Assessment: Reviewers are pointed to the rules for a change by a list each module keeps. Two modules leave out others
  they use, so a reviewer could miss a rule about restarts or notifications and let a mistake through. Partly correct.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. Partly fixed since: `service/capture` gained its
  missing entries (bac075629, #5546), `procs` gained farhelm-proto (0f8b60bce, #5834), and `host_launch` gained
  farhelm-proto (402b93498, #5489). Still missing: `host_launch` omits crates/farhelm-proto/src/launch (used at
  host_launch.rs:419, 491 and host_restart.rs:101), `procs` omits the same module for its conversation types, and the
  GUI `layers` module omits crates/farhelm-proto (notices_bell.rs:51, rail_notices.rs:48) and session_list
  (notices_bell.rs:67, rail_notices.rs:66, sounds/owner.rs:45). Bucket: `other`. `other` fits: it affects reviews, not
  the product.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  remaining dependency entries to the three module manifests. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-launcher-split-underdeclares-and-breaks-routing.md

- Outcome: `fix spec`
- Assessment: Nobody using Farhelm sees this. Someone changing how sessions are launched, or how templates are edited,
  could be given an incomplete reading list and miss a rule their change affects. Partly correct. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. Most of the finding is fixed on main: hosts, session_list and
  session_pane now depend on launcher/launch (session_list also on launcher/recents), launcher/search depends on launch,
  model and recents and names R-G9KB0, and launcher/launch implements helm-connection and pins R-07RYQ. Remaining:
  launcher/launch/CONTRACT.md's depends omits launcher/recents (R-AQDRR says the refusal is checked in
  launcher/request.rs) and its implements omits session-identity; templates/CONTRACT.md's depends omits launcher/launch
  although templates/dispatch.rs:70 and templates/editor.rs:84 import launcher::request::Recipes. Paths under
  crates/gui/farhelm-gui/src/. scripts/spec-for check reported 0 errors, so the check does not catch these. Bucket:
  `other`. `other` is right: no user effect.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  missing entries to the two module listings. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-gui-split-internals-unrouted-for-parent-files.md

- Outcome: `fix spec`
- Assessment: People and agents changing the launcher or Settings ask a tool which rules apply to the files they touch.
  After a reorganization it leaves out rules that those files implement, so a change could break one without its author
  being told it exists. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. I ran
  scripts/spec-for on launcher/draft.rs, launcher/view.rs, launcher/view/more_options.rs, launcher/view/checkout.rs and
  settings/editing.rs. Only the parent `launcher` and `settings` modules are routed. Not listed: R-NTGC2 and R-84YN8
  (launcher/search), R-AVXBQ, R-SK9D8, R-TBNWK, R-T7TEN and R-T0FGA (launcher/launch), R-KT8B8 (launcher/model), R-6Z0H7
  and R-PWD01 (settings/tensorlake), R-82HQS (settings/ntfy), R-0SXH8 (settings/credentials). R-AVXBQ itself names
  launcher/view/more_options.rs as its place. The split was commit 9341d19e0 (2026-12-13). The introduction of
  launcher/INTERNALS.md still claims subjects that moved out. Bucket: `other`. `other` is right: no shipped behavior is
  affected.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Move the
  rules implemented by parent files back to the parent's internals, or add dependency edges from the parents to the
  child modules, and correct the launcher introduction. Edges are fewer lines but undo part of the split's size saving.
  No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-settings-split-drops-security-and-tensorlake-routing.md

- Outcome: `fix spec`
- Assessment: Someone changing Settings asks the project's tooling which rules apply. Several security and sandbox rules
  are missing from the answer since the code was split up, so a change that breaks one could pass review unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Read the current manifests.
  settings/CONTRACT.md doesn't implement the security part and lacks R-1E8H3, R-8YYQY and R-VYXY7.
  settings/ntfy/CONTRACT.md lists only R-TJ3KT, not R-NBT3T. settings/credentials/CONTRACT.md lacks the Tensorlake
  settings module, its wire dependency and the sandbox host part. settings/recipes/CONTRACT.md lacks the sandbox host
  part and R-DP4DG (it has R-QRKZW). Bucket: `other`. other is right: no wrong behavior today.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  missing entries to the four manifests. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-r-p529b-and-r-kfy26-dropped-obligations.md

- Outcome: `fix spec`
- Assessment: The app behaves correctly. The written rules no longer say plainly what happens when you restart with
  changed settings and the agent had saved no conversation (your changed settings start fresh), so a later change could
  break that without contradicting any rule. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. Both were shortened in 26f15b72e (#5463); I read the old text in its diff. R-KFY26
  (CONTRACT/sessions-restart.md:24, 181): confirmed. The old summary said `(Restart with: the replacement launch's)`;
  neither summary nor detail says it now, though the test restart_with_starts_the_replacement_when_nothing_was_saved is
  still cited. R-P529B (crates/gui/farhelm-gui/src/session_list/CONTRACT.md:163, detail 527-535): partly. The summary
  still says to drop the pending operation and follow pushes, but its `(detail)` pointer leads to nothing about that
  answer. The two obligations it lost survive elsewhere: no late count in R-1CJK0's detail, no immediate whole-sandbox
  offer in R-6T8VQ, both for containers in R-19PR4. Bucket: `other`. `other` is right: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-P529B, R-KFY26.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Restore the
  replacement-launch clause in R-KFY26's detail, and give R-P529B's detail a sentence that points to R-1CJK0, R-6T8VQ
  and R-19PR4. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## trailing-hosts-terminal-split-omits-depends-and-implements.md

- Outcome: `fix spec`
- Assessment: Developers and agents ask a lookup tool which rules apply before changing code. For the code that connects
  to running terminals, the tool leaves out several relevant rule files, so a change could break a promise about running
  sessions without the author having seen it. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. crates/farhelm-supervisor/src/hosts/CONTRACT.md:3 `depends` lacks hosts/terminal although line 4 exports
  it, and hosts/agent_client.rs (~699-723) implements a trait from it. Running spec-for on agent_client.rs alone does
  not route hosts/terminal/CONTRACT.md. Running it on terminal_process.rs alone does not route the shared
  running-sessions file or the delete, restart, session-creation and direct-agent parts. hosts/terminal/CONTRACT.md:4
  declares a shorter `implements` list, and CONTRACT/SHARED/running-sessions.md:2 does not list hosts/terminal as a
  participant. Other parents do declare a dependency on the children they export. Not verified: Which exact parts belong
  in `implements` is a judgment; I checked the routing, not each part's rules against the code. Bucket: `other`. `other`
  is right: no effect on users.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  missing dependency, the missing implemented parts and the shared-file participant to the manifests. Can be done
  together with trailing-manifests-omit-grok-and-delete-consent.md. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-hosts-terminal-split-leaves-stale-path-citations.md

- Outcome: `fix spec`
- Assessment: Six places in Farhelm's written rules send the reader to a file that no longer holds the rule they
  mention. A maintainer has to look the rule up by its number instead. Nothing in the app is affected. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-KQHJK is in hosts/terminal/CONTRACT.md:342 and
  R-4TBST in hosts/terminal/INTERNALS.md:94. Still naming the old files: CONTRACT/process-cleanup.md:240,
  direct_agent/INTERNALS.md:84, 319 and 385, hosts/terminal/INTERNALS.md:99 and service/sweep/INTERNALS.md:99. Other
  mentions of hosts/CONTRACT.md are right: R-K6QFQ and R-SCC4F still live there, and agent-host/CONTRACT.md:188 is about
  verified signalling. Bucket: `other`. other is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-VWAAM, R-KMFRF, R-BQ832, R-BYFGV, R-4TBST, R-E9QT5.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Correct the
  six paths. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-service-core-vendor-manifest-underdeclares.md

- Outcome: `fix spec`
- Assessment: The code that handles each kind of agent does not declare that it sends notifications or covers two of the
  agents. A reviewer could miss the rules on notifications or on those agents and let a mistake through. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. service/core/vendor/CONTRACT.md declares
  dependencies on proto, agent_kind, procs, service/capture and store only. The code also uses service::notifications
  (codex.rs:51, 275; grok.rs:10, 69; omp.rs:19; positional.rs:37-87) and launch types (grok.rs:70). positional.rs around
  67-88 holds the Antigravity and custom agent policies, but neither agent's part is listed. The
  service/core/CONTRACT.md summary still describes per-agent admission as living there. Bucket: `other`. `other` fits:
  it affects reviews, not the product.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  missing dependencies and agent parts to the manifest, and correct the parent module's summary. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-r-mt5qx-dropped-template-name-bounds.md

- Outcome: `fix spec`
- Assessment: The written behavior says template names are held to "the bounds above", but no bounds are given. A reader
  could not tell how long a name may be or how many are allowed, and might change the limits by mistake. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/SHARED/agent-relay.md, R-MT5QX detail, says
  "It holds template names to the bounds above" and its summary promises exact bounds in the detail, but none are
  stated. The code uses 64 templates (handlers.rs:4272), 128 for a name's length (farhelm-proto/src/launcher.rs:532) and
  no control characters. Bucket: `other`. `other` fits: the code enforces the limits; only the text is missing.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-MT5QX.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State the
  count, length and character limits in the rule's detail. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-r-yrx91-dropped-github-token-4096-bound.md

- Outcome: `fix spec`
- Assessment: The app still limits how long a GitHub token sent to your machines may be. The written rule says the limit
  is given below it, but the number is missing, so a later change could alter it without contradicting any rule.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-proto/CONTRACT.md,
  R-YRX91: the summary ends `(bounds and semantics in detail)`, but the detail has neither 4096 nor 1 MiB as a number.
  The diff of 26f15b72e (#5463) shows both were in the old summary. Code and test are intact:
  crates/farhelm-proto/src/lib.rs:382 (MAX_SYNCED_GITHUB_TOKEN_BYTES = 4096) and 7791. R-FPK9Y states the 4096 bound for
  stored tokens in general. Bucket: `other`. `other` is right: the limit is still enforced.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-YRX91.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Put both
  limits (1 MiB and 4096 bytes) back into R-YRX91's detail. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-service-core-vendor-internals-unrouted-for-core-rs.md

- Outcome: `fix spec`
- Assessment: No effect on users today. Someone changing how Farhelm records an agent's conversation is not pointed at
  several of the rules for it, so a later change could break one unnoticed. Partly correct. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. Running scripts/spec-for on core.rs lists only
  service/core/vendor/CONTRACT.md, which held no rules, and not vendor/INTERNALS.md. That file still holds R-NNE7T,
  R-9KS5Z, R-DAA2M, R-ARM0G, R-RJK57, R-PHNHV and R-7YANS, and core.rs implements several of them (the capture claim is
  at core.rs:17218, used at 17573 and 17647). Corrected: R-8G7M0 has since moved to service/core/CONTRACT.md in
  922007e57 (#5451), so that rule is routed again. Not verified: Whether moving the rules back would push the module's
  file over its size allowance. Bucket: `other`. other is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Move the
  rules the parent implements back to service/core/INTERNALS.md. Or promote the few that other files rely on to
  vendor/CONTRACT.md. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-r-a6jec-summary-reverted-unsupported-setting-exception.md

- Outcome: `fix spec`
- Assessment: If a chosen model or effort isn't available, Farhelm warns and starts anyway. The one-line summary of the
  rule no longer says so, and a developer reading only that line could make such a start fail. The product behaves
  correctly. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. 71c257c55 (#5383) added
  the exception to R-A6JEC's summary, and 26f15b72e (#5463) removed it. The summary was rewritten again in b664e66ff
  (#5752) and still begins "Apply mode, model and effort before the first turn and after `/clear`", with no exception
  for a choice the agent doesn't offer. Corrected: the finding says that the rule's detail never states the exception,
  but since b26a3c635 (#5556, 2026-12-14) it says for effort "one not offered then is a warning, leaving the agent's
  own", and it covers both settings for Restart and `/clear`. Only a launch's own model is left to R-ZE9PQ, which states
  it in full. Bucket: `other`. `other` is right: no effect on users.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-A6JEC.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add "(one
  the agent does not offer is a warning: R-ZE9PQ)" to the summary, and name the model in the detail sentence about
  effort. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-hosts-terminal-split-breaks-grid-and-agent-kind-routing.md

- Outcome: `fix spec`
- Assessment: Terminal rules were moved to a new place, but two modules still point at the old one. A reviewer changing
  how terminals are shown could miss those rules and let a mistake through. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. grid/CONTRACT.md:3 and agent_kind/CONTRACT.md:3 depend on `hosts`, not
  `hosts/terminal`, yet their code uses the terminal host types (grid_stream.rs:6, 143, 188, 253; agent_screen.rs:65).
  The queued plan paste-flags-and-proxy-secrets edits the grid manifest only for another field and does not fix this.
  Bucket: `other`. `other` fits: it affects reviews, not the product.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  terminal host module to both dependency lists. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-boat-tests-renew-toctou-usable-members.md

- Outcome: `fix code`
- Assessment: A developer extends the time on a pool of rented test machines. If one breaks while the command runs, it
  is extended too, which wastes a little of the budget. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. scripts/boat/boat-tests.ts runRenew takes the pool lock twice, and the second time it does not call
  renewMembers to check again which machines are usable. Bucket: `other`. The bucket fits, very rare and cheap.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Recompute the usable machines inside the second lock, with one test. About 12 lines, tests
  included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-config-replaced-stale-refusals.md

- Outcome: `fix code`
- Assessment: A switch in Settings failed to save, and you then import a configuration. The old error stays under the
  switch although the import replaced its value. Much more rarely, a switch can briefly show its value from before the
  import when you return to its page. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  settings.rs, configuration_replaced (about 2025-2052) resets the loaded sections but not the preference switches,
  Appearance, the terminal link choice or the idle timeout; its comment says they 'already show the pushed preference
  row', which is true of the value, not the error. Draft (drafts.rs) keeps a refusal: follow does not clear it, and only
  a new save or a new draft does. The late-read part also holds: reads of the ready-checkout, trust and hook switches
  write their answer with no check that an import happened (settings.rs, show and trust_known; configured.rs,
  read_answered), and a fresh read corrects them on the next visit. Not verified: That a slow read can really still be
  out when an import commits. The app keeps reads and the import on different routes by the finding's reading. Bucket:
  `other`. 'other' is right: a stale message.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Reset the four kinds of drafts in the same function. Leave out the import counter for late reads.
  About 30 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## trailing-custom-agent-discard-while-busy.md

- Outcome: `fix code`
- Assessment: You press Save on a custom agent and then Discard almost at once. Discard can still act although a save is
  on its way, so the form shows the old values while the new ones are being saved. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. settings/custom_agents.rs, discard_shown (about :766-777), checks
  only that the edit is the one shown. edit_revision (:405) leaves out saving and deleting. Save, asking to delete and
  deleting all check for work in progress; Discard is the one that does not. The button is not offered once the next
  frame is drawn, so the window is one frame. Bucket: `other`. other is right: a one-frame window.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Make Discard do nothing while a save or deletion is out, like the page's other actions, with a
  test. About 30 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## trailing-drift-codex-home-login-shell-escape.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks of new agent versions. Two Codex checks use a throwaway
  Codex folder. If the maintainer's shell startup files choose another Codex folder, those checks run in that real
  folder, may trust a temporary directory there, and fail or prove less. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:330-334 and
  screen_status.rs (CodexPrivateHome) pass the private folder through the launch environment (codex_home_launch_env,
  crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:1685), which the login shell's startup files can override.
  Grok's equivalent goes into the wrapper, after the shell (compile_drift_launch, mod.rs).
  docs/harness-drift-tests.md:355-359 documents the override and names the cases it affects, and the comment on
  codex_home_launch_env explains why a wrapper was not used, so this was a deliberate choice. The base case would fail
  visibly, because it checks the agent's environment and reads the profile from the private folder. No model turn is
  spent. R-J8PDG allows a per-launch profile in the real folder when the case deletes its sessions, and these do. Not
  verified: Whether the maintainer's shell exports this variable. Its value was not looked up. Bucket: `other`. `other`
  is right: the harm stays in opt-in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Pass the private folder through the wrapper too, as for Grok, in both cases, and drop the caveat
  from the docs. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## trailing-e2e-codex-tests-leak-real-codex-home.md

- Outcome: `fix code`
- Assessment: This affects only people who run Farhelm's tests. If their shell startup files choose a Codex folder, each
  run leaves four small settings files there. Codex ignores them, but they pile up in a folder the tests promise not to
  touch. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. harness.rs passes a private Codex
  folder through the launch environment (with_private_codex_home) and its docs say "no test can launch a Codex session
  against the developer's own Codex home". Shell startup files run later and can override it, as codex_profile_seams'
  own comment says (crates/farhelm/tests/e2e/structured_launches.rs). Three tests launch Codex through plain harness()
  and never delete the session: structured_launches.rs:1078 (two sessions), :2348 and :2454. The fake Codex answers with
  the folder it sees (CODEX_HOME_PROBE_ANSWER). login_shell_seams, with its private login home, is the fix the file
  already uses elsewhere; its docs say such tests need it. The file's line numbers for the last two tests have moved.
  Not verified: Not run with such a shell setup. Bucket: `other`. `other` is right: the harm stays in opt-in maintainer
  tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Start those three tests with the fixture's private login shell, and qualify the promise in the
  harness's docs. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## trailing-launcher-reset-choices-missing-busy-guard.md

- Outcome: `fix code`
- Assessment: You answer a safety question in the launcher and, before the screen updates, click Reset choices. The
  reset still goes through, clearing your form and dropping the launch you had just confirmed. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. launcher/view.rs:1768 `reset_choices` does not check whether
  an answer is being sent; only the button's drawing (about :3286) is made busy. `cancel` (:1808) and `press_at` (:1581)
  check for themselves. `changed()` (about :1116) drops the pending YOLO question. launcher/view/save.rs:39
  `open_save_panel` checks only one of the two states. Not verified: Not reproduced; it follows from reading the guards.
  Bucket: `other`. `other` is right: only the form's contents are lost.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Return early from the reset while either answer is out, as the neighboring actions do, and check
  both in the save panel. About 25 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-launcher-template-heading-id-collision.md

- Outcome: `fix code`
- Assessment: If you name a template "heading", its row in the launcher shares an internal identity with the section
  title above it. No visible effect was found. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. launcher/view/search/start.rs (about 290) gives the section title the fixed id launcher-template-heading,
  and the rows (about 763) use launcher-template- plus the template's name, inside the same parent. Duplicate ids stop
  the app only in debug builds with assistive technology active (R-VZ0AB). Not verified: Whether a release build
  misreports either item to a screen reader. Bucket: `other`. `other` fits.
- Decision: One question settled 12 findings: "Should these internal loose ends be tidied, although nothing goes wrong
  today?" The maintainer chose "Fix the six small ones, drop the rest" on 2026-12-24: Each needs up to about 25 lines.
  For this finding that means `fix code`.
- Completion criteria: Give the section title an id that no template row can produce. About 6 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## trailing-model-enter-empty-leaves-stale-row-error.md

- Outcome: `fix code`
- Assessment: A model you highlighted disappears from the list and an error says so. You clear the field and press
  Enter; the list closes but the error stays, and Restart with stays blocked by it. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. launcher/view/model_field.rs:204 sets the error. The empty case
  (about 216) only calls close_model_list (282), which does not clear it. The field reports itself pending while an
  error is set (138), which blocks Restart with. Bucket: `other`. `other` fits: choosing any model clears it.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Clear the error when Enter on an empty field closes the list. About 10 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## trailing-prompt-contract-manifest-overdeclare.md

- Outcome: `fix spec`
- Assessment: Nobody using Farhelm sees this. Someone changing the confirmation dialogs is told to read everything about
  terminal tabs although only a rule or so applies, which hides the text that matters. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. prompt/CONTRACT.md's implements includes terminal-tabs, and its
  implements_rules is ["R-2PHC8"]. R-M0DN7 is cited three times across prompt.rs and its CONTRACT.
  .agents/spec-compliance-review.md:250 recommends naming individual rules when only one to three apply. Paths under
  crates/gui/farhelm-gui/src/ unless named otherwise. Not verified: I did not check every other rule the module cites
  for membership in the terminal-tabs part. Bucket: `other`. `other` is right: no user effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Replace the
  whole-area claim with the individual rule. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-r-5pk8w-still-promises-probe-isolation.md

- Outcome: `fix spec`
- Assessment: The written rules say automatic updates never hold up the check Farhelm makes when you add a host. In fact
  both share the same four places. In practice you'd have to have several unanswered sign-ins at once to notice, so this
  mostly misleads readers of the rules. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  R-5PK8W's summary lists "probes"; its own detail and R-WWEPC cover only runs and launches. The four plan slots are
  shared (crates/farhelm-helm/src/provisioning/service.rs:1111, 1953 for updates including automatic ones, 2326).
  Automatic updates plan one host at a time, so alone they hold one slot. Bucket: `other`. `other` is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-5PK8W.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Remove
  "probes" from the rule's summary. The larger alternative is a separate slot for automatic planning. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## trailing-r-c6p0z-still-scopes-non-restartable.md

- Outcome: `fix code`
- Assessment: For an old session that needs changed settings, the app correctly offers to replace it with an edited
  copy. One written rule promises this only for old sessions that cannot be restarted, so a reader could think
  restartable ones are treated differently. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. R-C6P0Z limits its sentence to sessions that cannot be restarted. R-2DFP2's detail states the wider rule:
  `For any legacy session (R-EY4Z6, R-C6P0Z) … offers Replace with in place of Replace`. Code and tests follow the wider
  one (crates/gui/farhelm-gui/src/session_pane/card_tests.rs:1233, 1297). Corrected: the two rules do not contradict
  each other; the narrower sentence is true, just confusing beside the wider rule that cites it. Bucket: `other`.
  `other` is right: wording only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix code`.
- Completion criteria: Keep the sentence in R-C6P0Z, which the maintainer kept on purpose on 2026-12-12, and point it to
  R-2DFP2 for the general case. About 5 lines, tests included.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## trailing-r-dk175-omits-r-jv4t2-exception.md

- Outcome: `fix spec`
- Assessment: Nothing goes wrong in the app. Closing Rename opened by its shortcut always returns you to the terminal,
  on purpose. The general rule says closing returns you to where you were and lists its exceptions, but not this one, so
  someone could 'fix' it and send your typing elsewhere. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. CONTRACT/keyboard-focus.md R-DK175 lists only R-M8STH and R-W310D as exceptions, and R-ZQNZD says
  focus wording elsewhere 'yields to' this part. R-JV4T2: 'closing that dialog returns focus to the terminal'. rename.rs
  `open_for_selected` uses `ReturnTo::Home`, and the test
  `closing_a_shortcut_opened_editor_returns_focus_to_the_terminal` starts with focus on a sidebar button and explains
  why. Not verified: Whether other dialogs that return to the terminal, such as quick-launch naming (R-GSGD4), need
  listing too. Bucket: `other`. `other` is right: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-DK175, R-JV4T2.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  Rename shortcut to the exceptions in R-DK175 and say in R-JV4T2 that it is one, as the other two do. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-r-ey4z6-stale-agent-clone-remedy.md

- Outcome: `fix spec`
- Assessment: Nothing goes wrong in the app. When an agent cannot copy a very old session, Farhelm now suggests only
  making a copy by hand. The written rule still says it also suggests replacing the session, which deletes the original,
  so someone following the rule could bring that advice back. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. R-EY4Z6 (CONTRACT/durability-and-upgrades.md:128-129) says all four actions refuse 'with a
  remedy naming Replace with or a new launch'. Both agent clone paths pass CLONE_REMEDY, 'the user can start a copy with
  Clone, which chooses a launch' (crates/farhelm-helm/src/agent_requests.rs:362, 4265, 4756), and mode_from_source
  appends it to the legacy refusal (sessions.rs:2512-2515). The comment at agent_requests.rs:358 says why. Commit
  0be30b0d5 (#5495) made the change on purpose. The legacy clone test (agent_requests.rs, around 11745) does not check
  the remedy. Not verified: The exact remedies of the other three actions were not re-read. Bucket: `other`. other is
  right: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-EY4Z6.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Reword
  R-EY4Z6 so that agent clone names Clone alone and the other three keep their remedy. Optionally assert the wording in
  the legacy clone test. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## trailing-r-w310d-lists-duplicate-outside-editor.md

- Outcome: `fix spec`
- Assessment: The written rule for where the keyboard goes after Keep editing lists the Duplicate button among the
  controls outside the editor, but it is inside it. Someone following the rule could change behavior that is right
  today. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. CONTRACT/templates.md:394
  (R-W310D) gives "New, Duplicate, or Close" as examples. Duplicate is in the editor's footer in templates/editor.rs,
  and leave_tests.rs about 84-86 and 138-145, like R-1AB5B, expect focus to return to Duplicate. The qualifier "when
  that click gave focus to a control outside the editor" softens the mistake but does not remove it. Bucket: `other`.
  `other` fits: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-W310D.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Remove
  Duplicate from the examples. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## trailing-rename-body-no-scroll-stop.md

- Outcome: `fix spec+code`
- Assessment: You rename a session whose current title holds many hidden characters, which Farhelm spells out below the
  field, or the rename is refused with a long message. If that text is taller than the window allows, only the mouse can
  scroll it; with the keyboard alone you can't read the rest. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. rename.rs builds its DialogFrame without `scroll_stop`, so dialog.rs makes the body scrollable
  but gives it no Tab stop, and nothing in that body can hold focus. Page Up and Page Down work only from a control
  inside the body. Eleven other shipped dialogs name a scroll stop. R-A06TZ: 'A scrollable region whose content holds
  nothing focusable gets its own tab stop with an accessible name.' R-SA17S gives Rename's Tab order as Close, title,
  Cancel, Save, so it needs a word for this case. The screen reader still gets the whole title. Not verified: How long
  the text must be to overflow in a normal window. Bucket: `other`. `other` is right.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix spec+code`. Rules to change: R-SA17S.
- Completion criteria: Give the dialog's body the existing scroll stop when it is shown, and note in R-SA17S that it
  then sits between the title and Cancel. About 30 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## trailing-spec-for-check16-bare-basename-false-positive.md

- Outcome: `fix code`
- Assessment: Nobody using the app sees this. The checker for the written rules takes a bare file name in a rule to mean
  an unrelated file elsewhere in the project and prints a false warning, which makes real warnings easier to miss.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. scripts/spec-for, named_file 5252-5268
  (falls back to a unique basename anywhere in the repository) and unrouted_rule_paths from about 5271. I ran
  `spec-for check --warnings` read-only: 0 errors, 377 warnings, and the three reported false positives are still there:
  R-T7RS3 and R-TMZS8 matched to .cargo/config.toml, R-YDKKK matched to
  review_feedback_queue/records/review-through-00de0b6c/manifest.json. The docstring shows the unique-basename fallback
  itself is deliberate. Bucket: `other`. `other` is right: warnings only, no product effect.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Either limit the basename fallback to the rule's own module subtree, or keep it repository-wide
  and exclude tool configuration, queue records and fixtures. Add a test for either. About 40 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-tunnel-consent-refusal-missing-aria-value.md

- Outcome: `fix code`
- Assessment: You use a screen reader and press Allow in the tunnel warning, and saving that choice fails. The reason
  appears inside the question and can be read there, but nothing speaks it when it appears, so you may not notice that
  Allow did not work. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Prompt::reason
  (prompt.rs:929-937) draws the reason in a plain div; the line itself is a label, so its words are exposed. Correction:
  the finding calls this a loss because the old places had an alert role. In the accessibility libraries in use an alert
  role alone announces nothing: live is off unless set (accesskit_consumer 0.38.0 node.rs:889-893), and both the Mac
  adapter (event.rs:236, 299) and the Linux one (adapter.rs:72-78) announce only live nodes. So the old notice was
  probably just as silent, and the suggested fix would not speak either. Every question that can fail shares this line.
  Not verified: Whether VoiceOver reacts by itself to the Mac alert subrole that the adapter sets for an alert role
  (node.rs:238). No screen reader run. Bucket: `other`. other is right: the text is readable, only not announced.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Mark the reason inside a question as a live label (as the trust hint does,
  session_pane/trust_band.rs:447). That covers every question that can fail. An alert role alone is not enough. About 35
  lines, tests included.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## trailing-tunnel-open-clears-failures-before-consent.md

- Outcome: `fix code`
- Assessment: A session still shows the message that a tunnel failed, and tunnels have since been turned off in
  Settings. You Cmd-click a localhost link, get the security warning and cancel it. The earlier message is gone although
  you dismissed nothing and no tunnel was started. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. Tunnels::open (tunnels.rs:601-620, `self.set_failures(Vec::new(), cx)` at 608 as its first statement)
  clears the kept failures before it asks whether consent was given and before the warning. The open itself is sent only
  later, from the warning's follow-up. Cancel, Escape or a refused consent save therefore clears the notice with no open
  started. Not verified: Not run. Bucket: `other`. other is right. What settles it: R-G4KWT (terminal/INTERNALS.md):
  "The failures stay in `SessionTunnels` until they are dismissed or the next open or close starts, so a view made after
  the state itself went still shows them (R-14Z7Z, R-97RYH)." A cancelled warning starts no open. The code has no
  comment defending the earlier clearing.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Clear the old failures in send_open, when the open is really sent, instead of at the click. About
  35 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## trailing-closed-run-cutoff-retraction-maybe-sent.md

- Outcome: `fix spec+code`
- Assessment: You press Escape to take back a waiting message, the connection drops, and the agent has ended by the time
  it returns. Farhelm puts the text under Up but does not say the message was dropped, and if another message was also
  on its way, the notice speaks only of that one. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. crates/gui/farhelm-gui/src/direct_agent/view.rs:3406-3445: on a closed run a maybe-sent take-back is put
  in the history and named with the ordinary wording, or only counted when a note is already up. drop_unsendable
  (view.rs:3571-3593) then replaces that note when another prompt was on its way. The text itself stays under Up, so
  what is missing is the notice. Bucket: `other`.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix spec+code`. In their feedback on the council's
  opinion, which doesn't change the scope, they added: "The only reason not to fix any such things would be a
  rarity/consequence versus extreme complexity tradeoff." Rules to change: R-A70GF, R-DBDAA.
- Completion criteria: Let the held plan do it: its closed-run note counts these too. Alternative without the plan: send
  maybe-sent take-backs through the closed run's existing drop path. About 45 lines, tests included. The rule states the
  behavior.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-status-line-hints-highlighted-row-when-none.md

- Outcome: `fix code`
- Assessment: You type a slash command with a value nothing matches. The line under the box may say Enter runs and Tab
  completes, although no row is selected and neither key does that. It shows only with agents that report no mode, model
  or effort. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:669-670 shows the menu's hint whenever the menu is shown,
  without asking whether a row is highlighted. complete_slash does nothing without one (view.rs:5528). Corrected: the
  code moved out of view.rs, and the words are now 'Enter runs, Tab completes, Esc closes' (view.rs:1098), no longer
  mentioning a highlighted row. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Show the menu hint only when a row is highlighted, and otherwise only 'Esc closes'; one test.
  About 15 lines, tests included.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## trailing-direct-agent-async-text-paste-closed.md

- Outcome: `fix code`
- Assessment: On Linux you paste text just as the agent ends. The paste can still go into the message box after it has
  closed. Nothing is sent or lost; the pasted text is just added to a draft you can no longer see. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. composer_pasted
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:5855-5880) has no closed, inert or retired check before it hands the
  paste back. Disabling the view drops a pending paste (about view.rs:2606), closing it does not. paste_via_kit still
  needs the box to be focused and unedited (components/text_input.rs:507-523), so only the time before the closed view
  is drawn is open. Not verified: Read from source only; the timing on a real Wayland desktop was not tried. Bucket:
  `other`.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Don't put a paste that finishes after the view has closed into the hidden draft. The text stays
  on the clipboard, and Farhelm says that it wasn't pasted. One test. (Two council members wanted this fixed: one would
  leave the text on the clipboard, the other would keep it available and tell the user.) About 25 lines, tests included.
- Execution: planned in `plans/queue/direct-composer-keys.md`

## trailing-screenshot-scenes-stale-5669-waits.md

- Outcome: `fix code`
- Assessment: A developer captures pictures of the app's screens to compare them. Many scenes wait for old wording the
  app no longer shows, so they time out and their pictures are missing. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. docs/gpui/screenshot-scenes.json still has old text at lines 132, 149, 158, 361,
  382, 391, 1118, 1140, 1194, 1476, 1841, 2237-2238, 2342, 2373, 2384, 2386, 2391, 2419, 2425, 2426, 2437 and 2439.
  Current wording: hosts/menu.rs:68, hosts/settings.rs:1886, hosts/add.rs:1582, order.rs:91, menu.rs:1043,
  containers.rs:507 and 530, save_panel.rs:441, dispatch.rs:385, draft.rs:364, remove.rs:114 and 119. The wording
  changed in #5669 (6add9ae0f). Corrected: the finding's line numbers have shifted; line 2263 is stale from an earlier
  change. Not verified: The batch was not run. Bucket: `other`. The bucket fits, development tooling only.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Update the waits to the current wording. Alternative: wait on element ids where they exist, so
  wording changes stop breaking scenes. About 25 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## trailing-r-ejqpf-pick-vs-choose.md

- Outcome: `fix spec`
- Assessment: The product description quotes the message about a host that now reaches a different machine with the word
  "Pick", while the app says "Choose". A reader comparing the two would think one is a mistake. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. R-EJQPF quotes "Pick the host or folder again before
  launching." launcher/draft.rs:479 has "... Choose the host or folder again before launching.", asserted in
  launcher/folder_default_tests.rs. The app's wording came with the plain-language rewrite, commit 6add9ae0f
  (2026-12-16). The finding cites draft.rs:467; the line is now 479. Bucket: `other`. `other` is right: no user effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-EJQPF.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Change
  "Pick" to "Choose" in the rule's quotation. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## trailing-permission-help-omits-always-allow-and-yolo-claim.md

- Outcome: `fix code`
- Assessment: You hover over a session's permission mark to see how much the agent may do unasked. The help lists things
  that can change this but not your own "always allow" answers. For sessions without approval checks it states the
  checks are bypassed as fact, not as Farhelm's reading of the command. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. permission/words.rs:103 says "YOLO: runs with approval and sandbox checks bypassed".
  The caveat at :115-119 lists allow rules, hooks, plugins, sandbox settings, mode changes and updates that "can all
  change the behavior", without always-allow answers. R-X68AF names "always-allow answers" and "can loosen it"; R-PE5YE
  says "The YOLO hover describes Farhelm's classification and shows the recorded command." The words were changed
  deliberately in 6add9ae0f (#5669) and are pinned at session_list/row_marks_tests.rs:523; the old words remain in
  goldens/foundations.rs:589 and layers/tooltip_tests.rs:94. Paths under crates/gui/farhelm-gui/src/. Bucket: `other`.
  `other` fits: this is disclosure only; the agent's actual permissions are unaffected.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Restore the two points in the help and align the stale test copies. Alternatively change the two
  rules to match the shorter wording. About 25 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## trailing-yolo-refusal-hardcodes-press-launch-again.md

- Outcome: `fix code`
- Assessment: You are replacing or restarting a session without approval checks, and something changes while the
  confirmation is open. Farhelm tells you to press Launch again, but the button in front of you says Replace, Restart or
  Stop and restart. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/view/yolo_question.rs:392-395 and :514 contain the fixed words "Press Launch again" and "press Launch again".
  verb() at launcher/view.rs:2110-2117 names the button Replace, Restart or Stop and restart in the other modes, and
  view.rs:3188 already inserts the real name in a similar message. Corrected: the finding's line numbers (382, 501) have
  moved, and the same fixed wording also exists at launcher/view/sandbox_question.rs:114, which it does not name. Paths
  under crates/gui/farhelm-gui/src/. Bucket: `other`. `other` is right: confusing wording only; nothing runs without
  confirmation.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Insert the button's current name in the three messages, as the neighbouring message does, and
  test one non-launch mode. About 30 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-updater-warnings-claim-only-automatic-paused.md

- Outcome: `fix code`
- Assessment: An earlier install of Farhelm was interrupted. The warning says automatic updates are paused, so you try
  checking for updates yourself, and that does not install anything either until you finish the install. Partly correct.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/updater.rs:563 and 568
  (interrupted install and uninstall) and 1086 (unreadable installation) say automatic updates are paused, but a user's
  own check stops there too. Corrected: the warning at 586 (updates can't be verified) blocks nothing; each later check
  tries again, so `disabled` is wrong there in another way. The hover does also give the command that finishes the
  install. The wording came in with 6add9ae0f (#5669); the text before it said Farhelm `does not update itself`. Bucket:
  `other`. `other` is right: the warning still gives the right remedy.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say that updates are paused, or that Farhelm can't update itself, without `automatic`, and adjust
  the strings in the tests. About 15 lines, tests included.
- Execution: planned in `plans/queue/app-updates-keep-choices.md`

## trailing-feedback-close-tooltip-after-sent.md

- Outcome: `fix code`
- Assessment: After you send feedback, the dialog thanks you for a moment. If you point at the close button in its
  corner then, the hint still says "Close without sending", although your feedback has gone. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/feedback.rs:809 always sets the tooltip
  "Close without sending"; the footer button (around :757-766) does branch on `sent`. The success phase closes itself
  after 1.5 s (THANKS_SHOWN, :79), so the wrong hint is visible only briefly. Introduced by 6add9ae0f (#5669), the
  in-app copy rewrite. Not verified: Not run. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Choose the header tooltip by phase, as the footer button does. Do it together with
  feedback-failure-claims-nothing-sent.md. About 12 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## trailing-spec-rules-stale-after-5669-wording.md

- Outcome: `fix spec`
- Assessment: Nothing is wrong in the app. The rules still call the Welcome screen's link "Read Get started", while it
  now reads "Get started guide". They also say that the version's hover text explains that the number turns red, while
  it now says that it highlights so you can restart to update. A reader could restore the old texts by mistake.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  CONTRACT/feedback-announcements-help.md:33 and :180 (R-B54V2) and CONTRACT/session-view.md:51 (R-RGF7Y) say Read Get
  started; welcome/content.rs:126 says "Get started guide" with an arrow. desktop/INTERNALS.md:57 (R-VCW6N) says that
  the hover explains the red color and the restart menu; idle_tooltip in update_readout.rs says "When a newer version is
  ready, this highlights so you can restart to update." Bucket: `other`. other is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-B54V2, R-RGF7Y, R-VCW6N.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Name the
  link as it is now in both rules, and reword R-VCW6N to say that the hover explains that the version highlights when a
  newer one is ready to restart into. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-shortcuts-dialog-launch-sequence-digits.md

- Outcome: `fix code`
- Assessment: You open the keyboard shortcuts list to learn the quick-launch sequence. One line says digits type a
  template's name and another says they add a numbered template, with nothing about when each applies. You have to find
  out by trying. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. shortcuts.rs:232 lists
  "Letters / digits" for typing a template name, and 236 lists "1–9, 0" for adding a numbered template. Under R-93XYS a
  digit adds a numbered template only when no word is in progress. Commit 6add9ae0f (#5669, 2026-12-16 copy pass)
  dropped the wording that said so. Bucket: `other`. `other` fits: help wording.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say that a digit adds a numbered template only before a word is started. Needs the user-facing
  text review. About 10 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## trailing-hook-band-copy-misstates-opt-in-and-suppression.md

- Outcome: `fix code`
- Assessment: You run Grok or Antigravity without the optional conversation tracking. A hint above the terminal says
  Farhelm couldn't track the conversation, as if something broke. Its Don't show again button also turns off the setup
  offer you get when launching that agent, but says only that it hides this reminder. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. hook_band.rs:26-34 shows the hint only when setup was not
  requested. The text is "Farhelm couldn't track this session's conversation automatically." (draw,
  'hook-setup-band-copy') and the tooltip "Don't show this reminder again for this agent". dismiss saves the preference
  shared with the launcher's offer (its doc: 'the same preference as the launcher prompt'; R-DWXAQ, R-3D40R). Both texts
  came with the plain-language rewrite 6add9ae0f (#5669). Settings can restore both, and a second sentence plus the
  Settings button point to the remedy. Bucket: `other`. 'other' is right: wording, reversible in Settings.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say that conversation tracking isn't turned on for this session, and that the button hides both
  this hint and the setup offer when launching. The user-facing text review applies. About 20 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## trailing-tunnel-list-offline-note-contradicts-r-psnsb.md

- Outcome: `fix code`
- Assessment: You open the list of tunnels of a session. It says that open tunnels stay active even if the host goes
  offline. In fact nothing gets through while the host is away; only the port on your Mac stays reserved until the host
  returns. You may look for the fault in your own server. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. tunnels.rs:1411 has the sentence. R-PSNSB: a host disconnect fails new tunnel connections until the
  host returns, and its test covers an idle relay being ended. What stays is the listener, which can still be closed
  (R-SGXW9, R-C5RDQ). The sentence is always shown in the list, so everyone who opens the list reads it. Bucket:
  `other`. other is right.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Reword it, for example "Open tunnels pause while the host is offline and work again when it
  returns". About 8 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## trailing-trash-confirmation-dangling-also.md

- Outcome: `fix code`
- Assessment: Trash on a host holds only entries that Farhelm could not check. You press Delete all, and the question
  begins "Also try to delete 2 unchecked entries", as if a first part were missing. It makes you wonder what else would
  be deleted. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. listing.rs confirmation_text
  writes "Also try to delete ..." whenever there are unchecked entries, while the first paragraph is written only when
  there are checked checkouts. listing/tests.rs:320 pins the dangling sentence for unchecked entries alone. Bucket:
  `other`. other is right: the meaning stays clear.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say "Try to delete" when no checked checkouts come first, and update the test. About 8 lines,
  tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## trailing-too-new-host-hover-drops-protocol-version.md

- Outcome: `fix spec`
- Assessment: When a machine runs a newer Farhelm than yours, the hint names both builds but not the protocol versions
  the spec promises. A reader of the spec would expect a detail the app no longer shows; the user still learns which
  side is newer. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/hosts/identity/phase.rs around :233-244 names builds only, while the version-skew case
  still names both protocols. R-15A3P says the hover "names the host's version, the helm's, and their protocol
  versions". 6add9ae0f (#5669), the in-app copy rewrite, removed "both speak protocol". The test in phase/tests.rs
  around :166-200 lost the assertion, but its doc comment still claims it. Not verified: Not run. Bucket: `other`.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-15A3P.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Change the
  rule to name protocol versions only when they differ, and correct the test's comment. Alternative: put the protocol
  versions back in the hint. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## trailing-host-credentials-first-contact-replaced-alert.md

- Outcome: `fix code`
- Assessment: You add a host that has never connected and open its settings to fill in credentials. When it connects for
  the first time, a red message says the host was replaced or reinstalled while settings were open, which did not
  happen. You have to reopen the settings, and may worry that something is wrong with the machine. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:
  `pushed()` sets `identity_changed` whenever the pushed identity differs from the expected one, so no-identity to first
  identity counts. `outcome_lines` (about :900) then says "This host was replaced or reinstalled while settings were
  open." in the danger color, and about :946 "Saved and delivered before the host changed." The tunnels page has a
  milder form (hosts/settings/tunnels.rs:67, 339, 383-384: "Reopen Host settings to configure tunnels for the new host
  identity."). The test at hosts/settings/tests.rs about :1937 checks only the "Reopen Host settings" part. Freezing the
  form is required (R-VJ0D4, R-KRECB, R-1Z8ZE); only the words are wrong. Bucket: `other`. `other` is right: nothing is
  lost or exposed, only the explanation is false.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Word first contact separately from replacement on the credentials and tunnels pages, for example
  that the host connected for the first time and the settings must be reopened. About 60 lines, tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## trailing-host-credentials-save-frame-omits-discard-offer.md

- Outcome: `fix code`
- Assessment: You save a host's credential choices while the host connects for the first time. As the save ends, a
  Discard button appears, and a click made just before you could see it can throw away your unsaved choices in the form.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hosts/settings/credentials.rs:212
  `save_frame: ActionFrame<HostCredentialsView, bool>`; `footer_answers` captures only the draft and the busy flag,
  while Discard is drawn only when not saving. After a first-contact identity change the busy flag stays true, so
  `ActionFrame::capture` (prompt.rs:1243-1280) reuses the snapshot already shown and the new Discard counts as
  presented. The tunnels page has the guard and a test,
  `tunnel_discard_waits_for_presentation_after_an_identity_refusal`. Not verified: Not reproduced; it follows from
  reading the capture logic. Bucket: `other`. `other` is right: only choices in an open form are at stake, not stored
  credentials.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Include whether Discard is offered in the captured offer, as the tunnels page does, and add the
  matching test. About 50 lines, tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## trailing-host-settings-connection-sidebar-omits-unsaved-dot.md

- Outcome: `fix spec+code`
- Assessment: In a machine's settings, pages with unsaved changes get a dot in the sidebar, except the Connection page.
  If you edit the address and switch pages, nothing in the sidebar reminds you. Partly correct. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/settings.rs:1714-1727
  (`page_edited`) returns false for Connection, although `connection_unsaved` (:1201) knows about its edits and closing
  the dialog (:1172) does ask about them, so no edit is lost silently. Correction: the false comment the finding cites
  was already fixed by 0b965189a (#5782). R-VJ0D4's detail says each page with unsaved changes is marked, while its
  summary names only Checkouts, Credentials and Tunnels. Not verified: Not run. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-VJ0D4.
- Completion criteria: Mark Connection from the state the close question already uses, and name it in the rule's
  summary. Alternative: keep the exception and state it in the rule's detail. About 25 lines, tests included. The rule
  states the behavior.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## trailing-overview-pillar-svg-advertises-retired-cursor.md

- Outcome: `fix code`
- Assessment: Someone deciding whether to try Farhelm reads on the project page or the docs front page that it has
  built-in integration for Cursor. After installing it they find that Cursor is not offered for new sessions. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. website/scripts/render-svgs.mjs:236-242 says
  "Built-in integration for Claude Code, Codex, Cursor, Pi, and more". Both website/src/assets/intro/pillars-dark.svg:51
  and pillars-light.svg:51 contain it, and README.md:49-52 and the docs index (index.mdx:11-12, 42-43) show them. Cursor
  was retired for new sessions on 2026-12-11 (b6913e8ad, #5297); the wording was rewritten with Cursor in it on
  2026-12-17 (d09757501, #5672). R-WQSFF: "Farhelm no longer offers Cursor as an agent type or command declaration".
  website/src/content/docs/docs/agents/cursor.md says the same. The README and index text do not name Cursor themselves.
  Not verified: Whether the maintainer left Cursor in deliberately; the commit does not say. Bucket: `other`. `other` is
  defensible, but this is the finding here that the most people would see; it deserves to go first.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Replace Cursor in that line and regenerate the drawings with the script. Two shapes: name another
  agent Farhelm integrates with, or just drop it ("Claude Code, Codex, Pi, and more"). The maintainer picks the words.
  About 6 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-spec-for-since-bookkeeping-suppresses-escalation.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. After a review, one follow-up edit both adds a small note file and
  changes a rule that another part depends on. The tool then reports that nothing new needs review, and the re-check can
  be postponed to the final review of the whole change. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. scripts/spec-for: resolve() uses the same reason text whether the affected module is listed in brief
  or in full (2325-2334, 2360-2369, 2374-2383). In resolve_diff_since, is_bookkeeping_only_expansion (3354-3359) looks
  only at new reason texts and excludes remapping and pin growth but not escalation, so with "owner" as the only new
  reason is_newly_routed is false (3360-3363) even though is_escalated is true. The existing test
  (scripts/test-spec-for.py:4934) covers the bookkeeping-only case, not the mixed one. Softened: the module's contract
  is still in the follow-up's reading list, only the "newly routed" marker is missing;
  .agents/spec-compliance-review.md:486-498 uses that marker to decide on postponing, and the final full review still
  covers the edit. Not verified: Traced in source, not run on a fixture. Bucket: `other`. `other` is right: maintainer
  tooling with a later review as backstop.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Record on each entry the highest tier that non-bookkeeping reasons gave it, and treat an entry as
  bookkeeping-only only if that tier did not rise. Simply excluding every escalation would bring back the false alarm
  the current test guards against. About 60 lines, tests included.
- Execution: planned in `plans/queue/tools-spec-lookup.md`

## trailing-trial-override-races-updater-startup-log.md

- Outcome: `fix code`
- Assessment: A release trial starts the app with a test update source and at once looks for a line in its log. The app
  may not have written it yet, so the trial fails although nothing is wrong. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. releasing/mac-vm-test/trial_guest.py about 124-136 reads the update logs once after
  launching. wait_running (guest_ui.py:22-41) is satisfied by the background service that survived the restart. The app
  looks up the login environment before it starts the updater, and updater.rs:390 then writes the line. No human step
  falls in between, and the gate retries only the 'remote' action. Corrected: the login lookup may take up to 30 seconds
  (login_path.rs:19), not 5. The Skydive bonus check shares this gate. Not verified: The real timing, and so how often
  the race is lost. Bucket: `other`. The bucket fits, but this is the most worthwhile of the release tooling findings.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Poll the logs until the line appears, with a deadline longer than the login lookup's limit. About
  20 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-trial-staging-failure-wedges-pair.md

- Outcome: `fix code`
- Assessment: During a release trial, copying the test files to a test machine fails. The tool then can neither collect
  results nor stop the trial, and the documented recovery does not work. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. releasing/mac-vm-test/trial.py transition saves the pending task before the
  transfer. If the guest side never made its directory, the bootstrap's change of directory fails for the later export
  and inspect. trial_lifecycle.py:117 refuses to stop while a task is pending, and TRIAL.md:90 names collect as the
  recovery. Added: Skydive shares the bootstrap but has an escape for a failed export; the trial has none. Bucket:
  `other`. The bucket fits, rare maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Clear the pending task when staging fails before the guest has started. Alternative: give the
  trial the same failed-export escape Skydive has. About 30 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-trial-ps-lstart-tz-and-width-mismatch.md

- Outcome: `fix code`
- Assessment: A release trial compares process start times read in two slightly different ways. With a custom time zone
  set or a very long command line, the same process can look different and the trial fails wrongly. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. releasing/mac-vm-test/trial_commands.py about line 57 keeps
  the caller's environment and does not ask for full width. trial_monitor.py:44 uses a clean environment and full width.
  trial.py observed_prefix compares the two. guest_operations uses UTC for its own start times. Not verified: Whether
  the test machines set a time zone variable, which the time mismatch needs. Bucket: `other`. The bucket fits, very
  rare.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Use the same fixed environment and full-width option in both places. About 10 lines, tests
  included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-r-9a5tq-rewrite-and-r-bq832-miscitation.md

- Outcome: `fix spec`
- Assessment: Nothing goes wrong for you that anyone has shown. A rule about cleaning up after a failed restart was
  quietly narrowed in a change labelled as tests, and it points at another rule for the reason, which doesn't give it. A
  reader would believe the exception had been decided when it may not have been. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. Commit 78cc81656 (#5732, 2026-12-19, typed `test:` with an empty
  body) rewrote R-9A5TQ (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md, about 148 and 516-528) to
  cover terminal restarts only, citing R-BQ832. R-BQ832 says only that a failed Restart records no pending cleanup while
  the session exists and that its launch record stays. In service/core/direct_agents.rs (about 3800-3905), a direct
  agent's restart leaves its scope for later only if the sweep fails, and the branch for a confirmed ended host only
  logs a warning. Not verified: That the session row can't disappear during such a restart (deletes wait on the same
  lock) is the reviewer's claim; I did not enumerate every path. Why the rule was narrowed isn't recorded. Bucket:
  `other`. `other` is right: rule text, with no known effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-9A5TQ.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Drop the
  citation and state in R-9A5TQ itself why direct agents are exempt. The other shape is to make the direct agents' code
  follow the original rule (60 lines or more). No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-todo-picker-read-efforts-unfenced-status.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. If the maintainer's notes on a longer effort quote a log or example
  with a line starting with "Status:", the planning tools refuse those notes until the line is changed. Notes that lack
  their own status but quote "Status: open" are wrongly taken as open. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. scripts/todo-picker.py:216-231 matches every line starting with `Status: ` in the
  whole brief. Ran the function on two sample briefs in scratch: the first raised "invalid effort connect.md: check
  slug, title and Status", the second returned disposition open. The neighbouring plan_links (245-246) already ignores
  fenced text. None of today's five briefs has a second such line, so nothing is broken now. The refusal is loud and
  names the file. Bucket: `other`. `other` is right: maintainer tooling with a loud failure.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Skip fenced lines with the scanner the plan code already uses, or read the status only from the
  header before the first section. Add the two samples as tests. About 30 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-todo-picker-plan-links-ignores-open-fence.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. If a plan file has a code block that is never closed, the tools do not
  see which larger effort it belongs to. The maintainer can then approve the finished plan without the reminder to first
  record what was learned for that effort. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  scripts/todo-picker.py:245-248 uses the section scanner in scripts/plans-queue.py:341, which discards the "fence left
  open" result (_scan_fences, 310-338). Ran plan_links in scratch on a plan with an open fence before the Effort
  section: it returned no link and no error. scripts/plans-landing/landing.py:797-821 then finds no link and
  require_review_record passes. While the TODO entry still exists, the mismatch check in check_board catches it; the
  last PR normally removes that entry. The deleted plan and report stay in git history. Not verified: Whether any plan
  file has ever had an unclosed fence. Bucket: `other`. `other` is right: maintainer tooling, and what is deleted is
  recoverable from git.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Raise an error in plan_links when the scanner reports an open fence, with one test. Alternatively
  refuse open fences for every plan file in the queue's own check. About 15 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-todo-picker-bold-before-colon-links.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. If someone writes the plan label on a to-do entry with the bold ending
  before the colon, the planning tool does not notice the link and offers the item as unplanned. The maintainer could
  plan the same work twice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  scripts/todo-picker.py:81-82 and 157-163. Ran parse_bucket on both forms: `**Plan**:` and `**Effort**:` return
  plan=None and effort=None without an error, while `**Plan:**` raises the intended error. TODO.md has no such entry
  today; lines 28-29 of that file give the plain form. Bucket: `other`. `other` is right: maintainer tooling, worst case
  is duplicate planning that a person would notice.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Allow emphasis marks on both sides of the colon in the two detector patterns, and add the two
  forms to the existing test. About 8 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-todo-picker-indented-blank-line-plan.md

- Outcome: `fix code`
- Assessment: No effect on someone using Farhelm. A to-do entry followed by an empty-looking line that contains two
  spaces is rejected with a message about the plan link being in the wrong place, although the link is fine. Running the
  formatter clears it. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  scripts/todo-picker.py:182-185 takes a line of two spaces as a continuation, and 158 compares the untrimmed rest (the
  Effort check at 162 trims it). Ran parse_bucket on the reported input: it raised "expected one final Plan reference
  after all nested bullets". Not verified: That the formatter strips such a line; assumed from its usual behavior, not
  run. Bucket: `other`. `other` is right: a spurious refusal in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Test for a blank line before testing for indentation, and add the input to the parser test. About
  8 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-acp-drift-outer-timeout-preempts-inner.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks of new agent versions. When Antigravity hangs while
  starting, for example because it needs a login, the check reports a plain timeout failure. It should show where
  startup stopped, or say that a login is missing. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. attach (crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:336-372) wraps its loop in a timeout
  of START_LIMIT, 90 s (crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:34), and gives the same limit to the
  two waits inside it, which start later. The outer one therefore always fires first on a hang and returns "ACP startup
  timed out before a ready attachment", so failure() never prints the phase or looks for a login or usage refusal. A
  start that ends in a failed phase still goes through failure(), so only a true hang is affected. Not verified: Whether
  a real Antigravity login problem shows up as a hang or as a failed start. Bucket: `other`. `other` is right: the harm
  stays in opt-in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Compute one deadline at entry and pass the time that remains to each inner wait, instead of the
  outer timeout. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## trailing-setup-ssh-signin-drops-stdout-and-master-check.md

- Outcome: `fix code`
- Assessment: When signing in fails while adding or updating a computer, Farhelm can leave out text that SSH printed, or
  not say that the login worked but left no usable connection. The same failure on an ordinary connection is explained.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/ssh_sign_in.rs
  ~250 keeps standard output only for session sign-ins, and ~306 makes the check for a missing shared connection only
  for them. Both limits come from #5734, before #5758 extended the diagnostics to setup. The setup test
  (ssh_sign_in/tests.rs ~409) covers only a lost client. R-9242Z asks for interactive SSH's error text and exit status
  for setup as well, but names neither standard output nor this check. Not verified: Which real servers or proxy
  commands print the useful text on standard output. Not executed. Bucket: `other`. 'other' fits: weaker diagnosis only.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Remove the two session-only conditions and extend the setup test. About 25 lines, tests included.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## trailing-cleanup-temporary-failure-drops-safe-refusal.md

- Outcome: `fix code`
- Assessment: The machine that runs your containers allows only a few SSH sessions at once, and the limit is full.
  Copying files to it fails, and so does cleaning up afterwards. Farhelm shows a general failure instead of saying the
  session limit was reached, so you don't know what to change. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. cleanup_temporary_failure (crates/farhelm-helm/src/provisioning/backend.rs:1756-1772) builds a
  new BackendFailure, which sets safe_refusal to None (backend.rs:387). redacted_reason (425) and rendered (437) use
  that field to name the session limit, so the reason is lost exactly when cleanup fails too, which a full limit makes
  likely. Not verified: Not reproduced against a real SSH server. Bucket: `other`. `other` is right: only the
  explanation is lost.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Keep the recognized refusal when the cleanup note is added to the original failure. About 25
  lines, tests included.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## trailing-recovery-card-omits-suspend-button.md

- Outcome: `fix code`
- Assessment: A sandbox session was interrupted, so its pane shows the recovery card. You choose Stop and suspend, the
  stop works but the suspend fails. The card shows the failure without the Suspend button that the sidebar row and the
  normal view offer beside the same message, so the sandbox may keep running until you find Suspend elsewhere.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. session_pane/header.rs, header_lines:
  returns nothing while the card shows, and otherwise adds the button with outcome::recovery and with_recovery (about
  705-711). card.rs, draw (about 444) adds only outcome::pane_line. The header's own Suspend, the row's button and the
  menus remain. Not verified: That Stop and suspend is offered on an interrupted session was not traced. Bucket:
  `other`. 'other' is right: Suspend is still in the header, the row and the menu.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Build the recovery button in the pane and pass it to the card, which wraps its failure line as
  the header does. About 50 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## trailing-skydive-p1-p2-error-latches-automation-failure.md

- Outcome: `fix code`
- Assessment: During a release test, a tool error in a less important check marks the whole run as failed. The
  maintainer cannot continue to the remaining checks or clean up normally, although the guide says such an error should
  not do that. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  releasing/mac-vm-test/skydive.py record marks an automation failure for a could-not-run problem in any tier. That then
  blocks the next tier (brick_test.py:1890 through 2117) and ordinary cleanup (2421). BRICK-TEST.md:32-34 says 'Neither
  a P1 nor a P2 failure invalidates P0, blocks cleanup or fences bonus passes', and :344-345 and :693-697 agree. Lines
  :774 and :1008-1011 say any automation or tool failure stops the attempt. The discard-failed route works around it.
  Bucket: `other`. The bucket fits, with one of the larger effects among the tooling findings.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Mark the run failed only for errors in the top tier and for permission blocks, record the others
  as could not run, and align the guide's stop wording. About 40 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-skydive-bonus-upgrade-skips-supervisor-wait.md

- Outcome: `fix code`
- Assessment: In a release test's optional upgrade check, the tool can look before the new background service has
  started. It then reports a failure although the upgrade is working. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. releasing/mac-vm-test/trial_commands.py gate waits for the supervisor only for the
  'local' action, while the bonus check in skydive_commands.py requires the new supervisor at once (see also
  checkpoint_contract.py:124). Corrected for likelihood: skydive_assignment.py:171-174 tells the operator to wait for a
  usable list and a connected local machine first, so the race is rare. Not verified: The real startup timing was not
  measured. Bucket: `other`. The bucket fits, rare maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Ask the existing wait to include the supervisor for this check as well. About 12 lines, tests
  included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-skydive-reconcile-skips-non-common-desktop-track.md

- Outcome: `fix code`
- Assessment: A release test checks twice that the app restarted only when expected. The second check skips some steps,
  so it would miss a fault only if the first check also missed it. Partly correct. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. releasing/mac-vm-test/skydive.py reconcile still tracks only the common actions.
  Corrected: the guest-side probe in skydive_commands.py already enforces every transition, so only the redundant host
  cross-check is affected. The claimed frame and app process mismatch can no longer pass: window_geometry.py:117
  require_samples rejects it since 472fca2e1 (#5908, 2026-12-22). Bucket: `other`. The bucket fits, less serious than
  the finding says.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Track every action's app process in the host's reconciliation, with a test per kind of
  transition. About 50 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-skydive-validate-addendum-raw-read-text.md

- Outcome: `fix code`
- Assessment: If a run's extra instructions file disappears during a release test, collecting results ends in a raw
  crash instead of a clear message. The maintainer has to work out what is missing and try again. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. releasing/mac-vm-test/skydive_commands.py validate reads
  addendum.md directly, and reconcile does not catch file errors (only KeyError, TypeError, RuntimeError, ValueError and
  OverflowError). Corrected: completed checks are not lost, because the pending task and reply are kept and collection
  can be retried once the file is back. Bucket: `other`. The bucket fits, very rare and recoverable.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Read the file through the existing guarded helper, or compare with the copy kept in the pending
  task, and add a test. About 15 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-skydive-before-remove-omits-captured-check.md

- Outcome: `fix code`
- Assessment: In a release test, an agent's conversation was never recorded before its machine is removed. The test
  notices only after adding the machine back, so the failure points at the wrong step. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. releasing/mac-vm-test/skydive_commands.py: the before-remove step
  checks only the session count, while require_readded requires a captured conversation for every session. The host's
  require_remote_host_start does not check it either. The test fails in both cases; only the explanation misleads.
  Bucket: `other`. The bucket fits, a misleading message only.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Require captured conversations in the before-remove step too, with one test case. About 12 lines,
  tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-voice-host-text-drops-bidi-isolation.md

- Outcome: `fix code`
- Assessment: Your microphone has a name in Hebrew or Arabic, or an error message contains such text. In the microphone
  button's hover text and in the message that changing the microphone failed, that name can swap the order of Farhelm's
  own words around it, which makes the line hard to read. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. voice/controller.rs `open` and voice/overlay.rs `devices` turn a device name into a plain string with
  accessible_name(), which leaves out the direction isolates. overlay.rs Picker::render joins it as "Microphone:
  {label}" for the hover help, and picker_error joins "{action} {reason}" for the notice, which main_view.rs:628 draws
  as plain text. The names are still escaped, so hidden characters cannot spoof anything. The button's own text, the
  menu rows and the Settings list draw the name alone, which is not a visible problem. Not verified: How such a name is
  really drawn was not checked. Bucket: `other`. other is right: characters are escaped, so there is no spoofing. What
  settles it: R-N9C6S (components/CONTRACT.md): "Host text is never concatenated with the app's words in any other way
  than a host sentence." R-95RYK: "Hover help may name a host value ... only as a host sentence". R-WJQ5D: "Treat device
  names as external text when displaying them".
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Keep device names as host text and build the hover help and the failure notice as host sentences.
  About 90 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- Execution: planned in `plans/queue/voice-stops-and-sends.md`

## trailing-terminal-voice-fails-open-on-ended-status.md

- Outcome: `fix code`
- Assessment: You dictate to an agent in a terminal, and the agent ends just as the recording finishes uploading.
  Farhelm may type the message at the ended agent, where it goes nowhere, instead of showing where the recording was
  saved. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. voice_destination_status in
  crates/gui/farhelm-gui/src/terminal/attached.rs ~1715-1730 checks the exit seen by the terminal, but returns any
  session status, ended ones included, and ignores that the row may be stale. upload_input ~1861-1885 withholds only for
  Waiting and omits Enter only for Unknown. So an ended status whose exit the terminal has not seen yet still types and
  submits. R-D30DP does not mention ended statuses. Not verified: How often the session status arrives before the
  terminal's own exit; the window looks short. Bucket: `other`. Other fits because of the tiny window, though the loss
  itself is of user work.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Match the status exhaustively and show the saved path for ended ones. Do it with
  upload-into-ended-terminal-vanishes.md, or inside keep-dictated-speech. About 50 lines, tests included.
- Execution: planned in `plans/queue/voice-stops-and-sends.md`

## trailing-direct-agent-clear-allows-voice-autosubmit.md

- Outcome: `fix spec+code`
- Assessment: You stop a voice recording that sends itself, and before its text arrives you type the command that starts
  a fresh conversation. The transcribed message is then sent by itself as the first message of the new conversation.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. run_slash
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:5283-5375) starts the new conversation without changing
  voice_generation, which only cancel_voice (view.rs:5580) does. So uploaded (view.rs:5644) and voice_prompt
  (view.rs:5676-5752) still see the same live surface and an empty box, and send. Bucket: `other`.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix spec+code`.
  Rules to change: R-27FD6.
- Completion criteria: Let a clear turn off automatic sending for recordings already under way, so the text waits in the
  box; one line, a test and a rule clause. Alternative: say in the rule that the message goes to the new conversation.
  About 30 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/voice-stops-and-sends.md`

## trailing-acp-drift-test-requires-deprecated-modes.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks of new agent versions. If Antigravity drops an old field
  that Farhelm already ignores, the check fails although Farhelm works. If Antigravity drops the approval-mode setting
  Farhelm does use, this check would not name it. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. Wire::record requires a non-empty result.modes.availableModes and any non-empty configOptions
  (crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:119-125), and opened() fails without both (:165-168).
  R-3CZP5: "read permission modes only from the `configOptions` entry with ID `mode`" and "Ignore deprecated `modes`".
  The check never looks for the `mode` entry, which the finding did not stress. A Guarded launch without that entry
  would still fail at startup. Not verified: Whether any Antigravity release has dropped the old field. Bucket: `other`.
  `other` is right: the harm stays in opt-in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Require a configOptions entry with ID `mode` that has options, and drop the check of the old
  field. Adjust the message and the sentence about modes in docs/harness-drift-tests.md if needed. About 20 lines, tests
  included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## trailing-brick-pool-serve-catches-exception.md

- Outcome: `fix code`
- Assessment: The maintainer interrupts the tool that prepares Mac test machines for a release check. It can stop
  without recording the failure, leaving a machine pair to sort out by hand. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. releasing/mac-vm-test/brick_pool.py:253 catches Exception, which misses an interrupt
  or exit. Its siblings catch BaseException (control.py run_foreground and brick_transition.py). Bucket: `other`. The
  bucket fits, maintainer tooling and rare.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Catch BaseException there, as the siblings do, and add one test. About 15 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-dead-warmed-peer-boots-mac-guest.md

- Outcome: `fix code`
- Assessment: The maintainer starts a release test on a prepared pair whose Linux machine has died. The tool still boots
  the Mac before it notices, wasting minutes before the pair has to be discarded. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. releasing/mac-vm-test/control.py start_pair checks each machine's
  state inside the parallel boot, so the other machine is already starting. brick_pool.serve does not check whether its
  child is still running, and use_reserve does not check that both are up. Bucket: `other`. The bucket fits, wasted time
  only and rare.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Check the already-started machines before the parallel boot. Optionally have the pool notice a
  dead child as well. About 20 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-tensorlake-cleanup-rebuild-drops-storage-error.md

- Outcome: `fix code`
- Assessment: If Farhelm's own database fails while you rebuild or clean up a Tensorlake recipe, you get a general error
  and the log does not record the cause. You or whoever helps you cannot tell what went wrong. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/tensorlake/hosts.rs:167-170 and 187
  discard the storage error. The older route logs it through storage_failure (environment/recipes.rs:1131). Bucket:
  `other`. Other fits.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Log the error in both places before returning the general message. About 6 lines, tests included.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## trailing-proto-direct-agent-manifest-omits-r-mc1dx.md

- Outcome: `fix spec`
- Assessment: If someone later raised the ten-minute limit on dictated recordings, Farhelm's own rule lookup would not
  list one of the places that enforce it. That place could be missed, and longer recordings would then be refused.
  Nothing is wrong today, because both limits are ten minutes. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. crates/farhelm-proto/src/direct_agent/CONTRACT.md:1-4 lists `implements` without
  `voice-dictation` and has no `implements_rules`. R-Q6JN1 there bounds a recording at 600,000 ms, the same ten minutes
  as R-MC1DX. Three other manifests pin R-MC1DX: gui direct_agent, gui terminal and farhelm-desktop.
  `.agents/spec-compliance-review.md`, "Manifest honesty", asks for exactly this pin when a module can break a rule of a
  part it does not own. Bucket: `other`. `other` is right: no effect on users.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add
  `implements_rules = ["R-MC1DX"]` to that manifest and run the spec check. No code change.
- Execution: planned in `plans/queue/rules-reach-their-code.md`

## trailing-ensure-snapshot-passes-build-intent-always.md

- Outcome: `fix code`
- Assessment: You set up a Tensorlake host just as another build of the same recipe finishes. Setup can start a second,
  billed build instead of using the snapshot that is now ready. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. crates/farhelm-helm/src/tensorlake/build.rs:566-582 reads the recipe row, then calls
  start_definition with BuildIntent::Always (from d2cbcf281). The OnlyMissing exits that would reuse a ready snapshot
  already exist at about 474 and 661. R-AM4NQ says "A ready snapshot is reused". Bucket: `other`. Other fits.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: Pass OnlyMissing instead of Always, with a test for a build finishing in between. About 40 lines,
  tests included.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## trailing-hidden-launcher-retains-recipe-build-pulse.md

- Outcome: `fix code`
- Assessment: You launch while a container recipe is building, and the launcher closes. Its "building" animation can
  keep ticking in the background until the launcher is released, using a little power with nothing visible. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/view/recipe_build.rs (about 221) updates
  its animation handle only while drawing. Submitting closes the dialog while the launcher itself is kept for the
  pending launch, so the handle stays held. I found nothing that releases it on hide. The settings page does so
  (settings/recipes.rs:558), and the comments in ticker.rs (about 300) forbid holding it while not drawn. Not verified:
  The cost was not measured. Bucket: `other`. `other` fits: no visible effect.
- Decision: One question settled 12 findings: "Should these internal loose ends be tidied, although nothing goes wrong
  today?" The maintainer chose "Fix the six small ones, drop the rest" on 2026-12-24: Each needs up to about 25 lines.
  For this finding that means `fix code`.
- Completion criteria: Drop the animation handle when the launcher is hidden, as the recipe settings page does. About 25
  lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-window-geometry-zoom-regression-downgraded.md

- Outcome: `fix code`
- Assessment: If a release broke the Mac window's zoom button, the release test could record that the check could not
  run instead of that it failed. The maintainer might then overlook a real fault. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. releasing/mac-vm-test/window_geometry.py: the zoom loop stops when
  the zoomed size equals the restored size, before the check that the window grew, and later toggles go unchecked. It is
  downgraded only if the operator also marked the check blocked; otherwise it is still a failure. Bucket: `other`. The
  bucket fits, very rare.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Treat no size change as a missed gesture only when the later toggles show zoom working, and
  otherwise as a failure. Keep the existing missed-toggle test cases passing. About 25 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-brick-transition-progress-undeleted-failed.md

- Outcome: `fix code`
- Assessment: The maintainer looks at a release test's progress after a machine pair failed but before it was deleted.
  The table says the check has not run, instead of saying what blocked it. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. releasing/mac-vm-test/brick_transition.py about line 143 reports 'Not yet run' for
  any pair whose phase is not deleted. test_deleted_pair_keeps_the_blocker covers only deleted pairs. The table corrects
  itself once the pair is deleted; no release decision reads it. Bucket: `other`. The bucket fits, display only.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Show the recorded blocker for failed pairs too, and extend the existing test. About 30 lines,
  tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-gui-hand-writes-build-snapshot-json.md

- Outcome: `fix code`
- Assessment: Nothing is wrong for users today. If the build request's format is changed later, the desktop app's
  hand-written copy could be missed, and building a missing snapshot from Settings would then be refused. Partly
  correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/recipes/build.rs (about :49)
  sends json!({ "only_missing": true }). The shared type is BuildSnapshot in crates/farhelm-proto/src/recipes.rs:355,
  which refuses unknown fields. Correction: R-5MTN3 is about the UI channel's envelope, pushes and collections, not this
  request body, so no rule is broken; R-MV2BV only says where recipe types live. Bucket: `other`. other is right: no
  visible effect.
- Decision: One question settled 12 findings: "Should these internal loose ends be tidied, although nothing goes wrong
  today?" The maintainer chose "Fix the six small ones, drop the rest" on 2026-12-24: Each needs up to about 25 lines.
  For this finding that means `fix code`.
- Completion criteria: Send the shared type instead of the hand-written object. About 5 lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## trailing-progress-pill-line-clamp-missing-ellipsis.md

- Outcome: `fix code`
- Assessment: While a session is launching, a long progress or error message is cut at its line limit with nothing
  showing that there is more. You may read half a sentence as the whole message. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. launcher/pill.rs:71 documents the line limit as the point where the
  message "ends in an ellipsis", but :256 uses `.line_clamp(MESSAGE_LINES)` without `.text_ellipsis()`.
  vendor/gpui/src/styled.rs:145-149 shows that the clamp sets only the line limit, and
  vendor/gpui/src/elements/text.rs:748-766 truncates with an ellipsis only when a text overflow is set.
  direct_agent/view.rs:9171 sets both. Correction: the finding cites vendor/gpui-pre, which is now vendor/gpui.
  Introduced by 3b63ec73d. Not verified: Not rendered, so neither the look of the cut nor which real messages are long
  enough. Bucket: `other`. `other` is right: cosmetic, with some loss of meaning.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Add the ellipsis call beside the clamp, with a test for a long message. About 25 lines, tests
  included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-restart-with-wakes-host-shown-connected.md

- Outcome: `fix code`
- Assessment: You press Restart in the settings editor just as the host goes to sleep. The button you saw did not
  mention waking, but the press wakes the host, which may be billed. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. launcher/view.rs:628 `SourceAction`, what the press compares with the screen, holds only
  consent, availability and template revision, not whether the press would wake the host. `host_refusal` in
  launcher/request.rs (about :520) accepts a connected or a resumable host, and `submit` then calls `begin_host_wake`
  (view.rs:1710). The default folder's equivalent already includes `can_wake`. R-XRNS6: "launches that retire a session,
  and Restart with act only on the action and consent already shown". Bucket: `other`. `other` holds. Unseen billed
  actions have been put in `high`, but here the user asked for the restart, which needs the host awake.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Add whether the press wakes the host to what was shown, so that a press on an outdated button is
  ignored, with a test. About 45 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-registered-sandbox-disk-advice-cannot-work.md

- Outcome: `fix code`
- Assessment: A Tensorlake host's snapshot has outgrown its disk. Setup tells you to increase the recipe's disk size and
  run setup again, but an existing host keeps its original disk, so the same error returns. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/tensorlake/build.rs:576-579 and 622-625
  give the advice, and provisioning/tensorlake_add.rs:1238 appends "; run setup again to continue". An existing host
  keeps its recorded size (tensorlake_add.rs, about 912-920). The probe skips its disk check on reruns and says
  enlarging would not help (about 940-946). "choose a larger host" at 1660-1665 is also impossible here. R-1Q83D:
  "Existing hosts keep the disk they were made with." Corrected: the other half of the advice, rebuilding the snapshot,
  can work. Bucket: `other`. Other fits.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: For an existing host, state its fixed disk size and name what works: rebuild a smaller snapshot,
  or remove the host and add it again. Optionally refuse earlier, at the probe. About 50 lines, tests included.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## trailing-recipe-label-truncates-sandbox-size.md

- Outcome: `fix code`
- Assessment: You pick a saved sandbox recipe with a long label in the launcher. The closed field cuts off its end,
  which is where the machine size is, and hovering over it shows only general help. You can launch a billed sandbox
  without seeing its size there. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/destination_rows.rs:225-228 builds "name (label) · size" and components/select.rs:493 draws it with
  `truncate()`. The closed control keeps the general help (:212-213); only the list's options get the full text (:230).
  The doc comment in environment_ui.rs about :1718 accepts the size being cut first "which is why the choice's help
  repeats all of it", which is true only of the options. Bears on R-X40DV and R-3PHWN. Not verified: At what label
  length the size is cut; no widths were rendered. Bucket: `other`. `other` is right: the size is still in the list and
  in the recipe itself.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Give the closed control the chosen recipe's full help, or let only the label shrink so the size
  always shows. About 50 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## trailing-review-page-unknown-fields-untested.md

- Outcome: `fix code`
- Assessment: The tool that builds the maintainer's plan review page rejects misspelled fields. If two of those checks
  were dropped, a misspelled 'needs a decision' note could vanish from the page and no test would notice. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. The landing tool rejects unknown fields in a plan
  summary (landing.py about line 920) and in a leftover (about 947). scripts/plans-landing/test-landing.py:632 onward
  tests only the effort case (line 680). A dropped check matters because decision_needed defaults to false. Bucket:
  `other`. The bucket fits, the checks work today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add two assertions beside the existing effort case. About 10 lines, tests included.
- Execution: planned in `plans/queue/tools-release-checks.md`

## trailing-consent-rules-misstate-replace-and-gaps.md

- Outcome: `fix spec`
- Assessment: Someone reading the rules would believe that a refused Replace has always already started the new session,
  and that buttons pause for only an instant after a question changes. Both are wrong in some cases, so a later change
  could be built on the wrong promise. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  CONTRACT/destructive-consent.md, R-SBZ3E (summary ~27, detail ~169) says a refused Replace already created its
  session. R-2PHC8 ('single Replace refuses up front before creating anything') and R-QT4W7 (the live read must confirm
  the failed run before creation) contradict that. R-MSEN9 (~92) calls the gaps one frame long, while R-G7ACS and
  R-2PHC8 describe gaps that last until the user answers. Bucket: `other`. 'other' fits: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-SBZ3E, R-MSEN9.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Limit the
  first statement to a refusal of the final delete, and name the longer gaps in the second. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## trailing-r-53q3v-omits-refusal-wait.md

- Outcome: `fix spec`
- Assessment: After an action is refused, Farhelm ignores Enter until the refusal is on screen, so you cannot retry
  something you have not read. One rule reads as if Enter works at once, so a reader could remove that wait as a
  mistake. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-53Q3V says "A fresh Enter
  there retries the action (including a deletion) even if..." with no mention of the wait. R-VMEW7 says answers other
  than Cancel do nothing until the refusal is on screen, and prompt.rs implements that when it settles (it advances its
  wording counter). The app behaves safely; only the rule text is incomplete. Bucket: `other`. `other` is right: the
  product already does the safe thing.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-53Q3V.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  condition to the rule, or point it at the rule that has it. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-enter-sends-fragment-when-default-withdrawn.md

- Outcome: `fix spec+code`
- Assessment: You type part of a command, see the agent's matching command selected in the menu, and press Enter just as
  the agent withdraws it. Farhelm sends the half-typed text, with any files, as an ordinary message instead of asking
  you to choose again. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hold_unseen_default
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:5471-5497): when no row is left it refuses only if an earlier press
  was already refused, so the first press passes and submit (view.rs:3938-4055) sends the fragment. A default replaced
  by another row is refused; one that simply disappears is not. Bucket: `other`.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix spec+code`.
  Rules to change: R-51AQN.
- Completion criteria: Refuse the first Enter too when the row on screen has gone, state it in the rule, and add a test.
  Fits beside enter-on-closing-choice-menu-sends-command.md and enter-follows-unshown-menu-visibility.md. About 50
  lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## trailing-sideways-swipe-test-cannot-scroll.md

- Outcome: `fix code`
- Assessment: Swiping sideways over a wide table should move the table and not the conversation. The test uses a
  conversation so short that it could not scroll anyway, so it would pass even if the swipe did move the conversation.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:213 uses two two-row tables plus notices and never asserts
  that the transcript has room to scroll. Partial cover exists: `panning_does_not_follow_new_output` (259) and a later
  test (about 1865-1925) that compares the scroll offset of crooked gestures over tables with prose. Not verified: That
  the content fits the test window was estimated from the row count, not measured by running it. Bucket: `other`. other
  is right: the shipped code is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add lines above and below, scroll to the middle, and assert room both ways before the swipe.
  About 12 lines, tests included.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## trailing-raw-input-approval-spec-conflict.md

- Outcome: `fix spec`
- Assessment: Farhelm's product promise says a permission question shows exactly what the agent wants to do. A more
  detailed rule accepts that details the agent puts only in its private fields are not shown. Someone relying on the
  promise would wrongly believe nothing can be missing. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. CONTRACT/direct-agents.md:408 (R-N40W8, summary at line 68): "The ask bar shows the exact command,
  path or diff the agent asks about, untruncated", with no exception.
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1135-1140 (R-2G0T3): "Accepted gap: action parameters placed
  solely in `rawInput` or `_meta` (without appearing in the title, content or locations) are not shown before Allow."
  The code follows the second. Not verified: Whether Antigravity ever puts something only in the private fields. Bucket:
  `other`. `other` is right for the wording. The hidden-details question behind it is about approvals and was ruled on
  2026-12-22.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-N40W8.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Name the
  exception in the product promise and point to the detailed rule. Alternative, if the 2026-12-24 decision should reach
  here: say in the question that the agent sent details Farhelm does not show (about 60 lines, both rules). No code
  change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-refused-host-unknown-product-spec-conflict.md

- Outcome: `fix spec`
- Assessment: When Farhelm permanently gives up reading a directly integrated agent, its session shows no status, even
  if it was listed as exited before. The product rules still promise that it stays exited, so a later change could bring
  back the less safe display and look correct. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. R-CZ0W6 (CONTRACT/durability-and-upgrades.md:251): "Sessions already known exited (including user-stopped
  ones) keep their status." The detail of R-4MQ7F (CONTRACT/agent-integration.md:181-182): "After a supervisor restart
  the helm keeps the last known status, if it has one, while the supervisor reports unknown (R-PR742)." R-N0Z5E, R-BDDCN
  and R-PR742 and the code (session_status in crates/farhelm-supervisor/src/service/status.rs) make a permanent refusal
  an authoritative unknown that replaces a recorded exit. R-NDD3T and R-A2A3P explain a missing status only as not
  classified yet. Correction, already noted in the file: R-4MQ7F is in CONTRACT/agent-integration.md. Bucket: `other`.
  `other` is right: only the text is wrong.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-CZ0W6, R-4MQ7F, R-A2A3P.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  exception to R-CZ0W6 and R-4MQ7F, and one line on the lasting no-status case to R-A2A3P or R-NDD3T. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## trailing-linux-remote-loopback-link-unwarned.md

- Outcome: `fix spec`
- Assessment: In the Linux desktop app you click a localhost link that a session on a remote host printed. Your browser
  opens that port on your own computer, which shows an error or some other program's page, and nothing says that it is
  the wrong machine. The Mac app warns about this. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. Tunnels::destination returns a direct open for anything but a Mac before looking at the session's host.
  The test a_loosely_spelled_loopback_link_opens_directly_where_loopback_is_right (terminal/attached/tests.rs:7404-7434)
  says that off a Mac such a link "already names the right machine", which is untrue for a remote session. The rules
  limit the protection to the Mac app (R-47Y29, R-99F5K) and give no reason for it. On Linux the app has no installer
  and is run from a build (R-8QWNH), so few people have it. Not verified: Not run. Bucket: `other`. other is right: a
  wrong page opens and no loss is shown.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-47Y29.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Accept the
  gap in R-47Y29 until the Linux tunnel work in TODO.md, and correct the comment of the test that covers it. No code
  change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## trailing-launcher-search-farhelm-picks-antigravity.md

- Outcome: `fix code`
- Assessment: You type "farhelm" in the launcher's search to find a folder or recent setup with that name. The first,
  highlighted result is the agent "Antigravity (Farhelm)", so pressing Enter changes the agent instead of picking your
  folder. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/search.rs:510
  `harness_word` lowercases the full label, which contains "farhelm" (crates/farhelm-proto/src/launch.rs:222), and agent
  rows match by containing the text. Agents are ordered before folders and recent setups, and `default_index` (:901)
  falls back to the first row. R-EYQVX and R-T7A0N do not accept this. The changelog fragment
  antigravity-farhelm-name.md says that `farhelm` finds the agent on purpose, but not that it comes first. Bucket:
  `other`. `other` is right: the wrong choice is visible and easily undone.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Rank an agent that matches only through the word in parentheses below folder and recent matches,
  or give agents explicit search words. About 40 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## trailing-restart-resends-custom-operands.md

- Outcome: `fix spec`
- Assessment: If you put a prompt after a bare double dash in an agent's custom flags, restarting the session adds those
  words to the resume command too. Depending on the agent, it might repeat the prompt or refuse to resume. Partly
  correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/launches.rs (about
  :684-712) appends the words after Farhelm's own arguments on resume as well as on a fresh launch, and
  custom_delimiter_keeps_every_farhelm_argument_in_options (:3689-3766) pins that.
  crates/farhelm-proto/src/launch.rs:345-369 says Muse's resume accepts only a session reference. The composed command
  is confirmed; what each agent does with it is not. Not verified: How each agent handles extra words on resume. Only
  running the agents could settle it. Bucket: `other`. Fits `other`; it would matter more if an agent were shown to
  rerun the prompt.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-DHX8N.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State in
  R-DHX8N that such words are sent again on restart. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## trailing-host-length-test-path-echo-check.md

- Outcome: `fix code`
- Assessment: Farhelm refuses an over-long path without repeating the whole path in the message. The test for that
  searches for text that is not in the path it uses, so a message that did repeat the path could go unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/store.rs
  ~23507-23600 builds the over-long path mostly from the letter y with a single x at the end, then checks that the
  message does not contain 'xx', which that path never contains. Partial correction: the exact text of the typed refusal
  is checked elsewhere in the test, so only text added around it is unguarded. Bucket: `other`. 'other' fits: test only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Build the path from the letter x. About 2 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## spare-record-limit-test-uses-invalid-json.md

- Outcome: `fix code`
- Assessment: Farhelm refuses to read an oversized record of its ready checkouts. It does so today, but the test uses a
  file that is also garbage and would be refused anyway, so losing the limit would go unnoticed. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. The test at
  crates/farhelm-supervisor/src/spare_checkouts.rs:1336 grows the file with set_len, which pads it with zero bytes and
  makes it invalid JSON, and asserts only is_err. The limit is checked at about line 187 (R-RX9VA).
  spare_build.rs:327-334 has the right pattern: pad with spaces and check the message. Not verified: No mutation was
  run. Bucket: `other`. `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Pad with spaces and assert the error message, as the neighbouring file does. About 8 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## long-prompt-file-refused-as-not-utf-eight.md

- Outcome: `fix code`
- Assessment: You start a session with a long message from a file, in a language with accents or non-Latin letters. The
  file is over the size limit, but Farhelm says it is not valid text, so you look for an encoding problem that does not
  exist. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. read_initial_prompt
  (crates/farhelm/src/main.rs ~1257-1270) reads up to one byte past the limit and decodes it as text in the same step.
  When that cut falls inside a multi-byte character, decoding fails before the size check, and the message is "cannot
  read a UTF-8 prompt". Files whose cut falls between characters get the correct size message. Not verified: Not run.
  Bucket: `other`. `other` is right: the refusal is correct, only its reason is wrong.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Read the bytes, check the size, and only then decode. Add a test with a multi-byte character at
  the limit. About 20 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## stdio-proxy-drops-connection-error-cause.md

- Outcome: `fix code`
- Assessment: The connection to a remote machine breaks. In some cases Farhelm's record of the error says only that
  copying data failed, without the reason, so you or a helper have less to go on. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm/src/main.rs:3238 prints only the outermost error,
  while line 3148 prints the full chain. The errors for data going to the remote side have context added, so their cause
  is lost. Correction: errors in the other direction have no added context and keep their cause. The helm copies this
  output into its log and the host's diagnostics (crates/farhelm-helm/src/transport.rs ~1085-1160). Bucket: `other`.
  `other` is right: diagnostics only.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Print the full error chain, as the neighboring command does. About 2 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## approval-notice-panics-on-closed-stderr.md

- Outcome: `fix code`
- Assessment: An agent asks to do something that needs your approval, from a script that has closed the command's error
  output. The command crashes when it tries to say it is waiting, so the agent sees a failure, while the request may
  already have reached you. You could approve something the agent believes failed and then asks for again. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm/src/agent_client.rs:552 prints the
  waiting notice with eprintln!, which panics if the error output is closed, and only then waits for the answer.
  Delete's message after success (crates/farhelm/src/main.rs:2842-2846) and the truncation notice (3014) have the same
  weakness. The restart warning (2771) comes before anything is sent. Create and clone already use a write that ignores
  the failure, with a comment explaining why (~2876-2903). Not verified: Whether a request in flight is withdrawn when
  the command crashes; not run. Bucket: `other`. `other` is acceptable since a closed error output is unusual; not
  `highest`.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Print these notices with a write that ignores failure, as create and clone do. Optionally widen
  the rule to every notice printed around an accepted request. About 30 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## agent-json-listings-print-raw-hidden-characters.md

- Outcome: `fix code`
- Assessment: An agent or you list sessions in the machine-readable form. If a title or another machine's text contains
  hidden or direction-changing characters, they reach the terminal unchanged and can make a line look different from
  what it says. The normal table shows them safely. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. crates/farhelm/src/main.rs:2991-3007 writes the reply with serde_json::to_string, which escapes ordinary
  control characters but not C1 controls or bidirectional and invisible characters. The table path uses safe_cell and
  is_presentation_unsafe (crates/farhelm/src/text.rs:86). R-GAA80 covers only the table. R-EGXWB keeps control
  characters out of titles, so for titles only invisible and direction-changing characters remain; other text comes from
  a remote machine. Not verified: Whether a common terminal acts on C1 controls sent as UTF-8 text. Bucket: `other`.
  `other` fits as display confusion. `highest` would need a common terminal that obeys these characters and a
  compromised machine.
- Decision: One question settled 13 findings: "Should a question or approval always show everything you are agreeing
  to?" The maintainer chose "Fix all" on 2026-12-24: Every question and card shows the whole action and what it leads
  to, or says what it can't show. Where Farhelm no longer knows what was reported, it withdraws the request and says so.
  For this finding that means `fix code`.
- Completion criteria: Write those characters as JSON escapes. Programs decode the same value, and the terminal shows
  nothing misleading. About 40 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## agent-clone-help-says-this-session.md

- Outcome: `fix code`
- Assessment: An agent reads the built-in help for copying a session. It says the folder and title come from the agent's
  own session, but they come from the session being copied, so the new session may open in a folder the agent did not
  expect. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm/src/main.rs
  (~486-491) says for both options "omitted copies this session's." The command requires an explicit source, and the
  agent manual (crates/farhelm/src/agent_instructions.rs ~235-236) correctly says the source's values are inherited.
  R-7K4D5 says clone "copies an explicitly named source". Bucket: `other`. `other` is right: help wording only.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Change both lines to say the source session's folder and title. About 2 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## licenses-output-panics-on-closed-pipe.md

- Outcome: `fix code`
- Assessment: You print Farhelm's license texts into a pager or show only the first lines. When the reader closes early,
  Farhelm prints a crash message instead of stopping quietly. Nothing is damaged. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm/src/main.rs:2054 uses print!, which panics when the
  output is closed, and there is no broken-pipe handling (the panic hooks at 2046, 2348 and 2414 are for the hook
  commands). The text is far larger than a pipe's buffer, so quitting a pager early triggers it. Not verified: Not run.
  The text's size, about 900 KB, is taken from the finding. Bucket: `other`. `other` is right: cosmetic.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Write the text with a call that treats a closed output as a normal end and reports other
  failures. About 15 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## checkout-config-host-number-not-shown.md

- Outcome: `fix code`
- Assessment: You want a different setup command for new checkouts on one machine, which can only be set from the
  command line. The command wants a number for the machine, and when you get it wrong it lists only numbers, so you must
  guess which machine each one is and could change the wrong one. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. crates/farhelm/src/main.rs (~1341-1410) takes a numeric "Registered host id". The refusal in
  checkout_config.rs (~1740-1850) lists only numbers, and confirmations say "host N". docs/github-checkouts.md uses
  `--host <id>` without saying where to find it. R-CNYS2 keeps per-host post-clone commands "command-line only", so
  there is no way around it for that setting; the checkout folder can be set in the app. Not verified: Whether another
  place in the app shows the number; I found none. Bucket: `other`. `other` is right: an advanced setting, and a mistake
  can be undone.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Smallest: show each machine's name beside its number in the refusal, the confirmations and the
  settings output. Larger: accept the machine's name too, about 100 lines and a rule change. About 30 lines, tests
  included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## agent-manual-omits-open-url-approval-wait.md

- Outcome: `fix code`
- Assessment: An agent asks Farhelm to open a link for you. Its instructions list the actions that wait for your
  approval but leave out links, so the agent may use a short time limit and give up before you have answered the
  question on your screen. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm/src/agent_instructions.rs (~255-256) lists "spawn, create, clone, rename, stop, restart, delete and the
  template writes" as waiting up to 9 minutes. Links appear only later, as something one permission does not cover.
  R-RS4TZ lists opening a link among the verbs that wait. The prompt verb is also absent from the list, but on purpose:
  it is turned off, and a test keeps it out. Bucket: `other`. `other` is right: an annoyance with an easy retry. What
  settles it: R-TFNEP: the manual "says … that acting verbs may wait up to nine minutes for the user (so run them with a
  long enough timeout …)". R-RS4TZ: "The acting verbs are … `prompt` and `open-url` …. Each goes through the helm and
  waits for the user's approval."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Add opening a link to the list of actions that wait, and add the phrase to the existing manual
  test. About 5 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not
  counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back
  to the maintainer.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## mac-hook-prints-error-during-uninstall.md

- Outcome: `fix spec+code`
- Assessment: You uninstall Farhelm on a Mac while an agent is still running. The agent's connection to Farhelm fails
  with an error that may appear in the agent's own screen, although Farhelm promises to stay quiet there. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. scripts/install.sh: the installed forwarder keeps
  only the custom agents' conversation report quiet. Any other call, agent hooks included, prints 'could not start
  version … it is being updated or uninstalled' after three attempts and exits 127. The program's own quiet refusal for
  hooks (main.rs:1812-1890) is never reached through the forwarder. R-6XA7Y wants hooks to refuse 'silently and with
  status 0' and R-Z9T8Q keeps diagnostics out of the user's session, but R-7340V says the forwarder 'prints one line and
  exits 127', and R-YMYVG and R-V7BFG except only the custom reporter. The test in version_lock_forwarder.rs runs the
  program directly. R-3A4GF tells the user to stop sessions before uninstalling. Not verified: How each agent displays a
  hook that exits with 127. Bucket: `other`. The bucket fits: rare, brief, no loss, and the user was told to stop
  sessions first.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-7340V, R-YMYVG, R-V7BFG.
- Completion criteria: Make the forwarder quiet for agent hooks as well, including the empty answer Antigravity expects,
  with a forwarder test and matching rule text. Alternative: state in the rules that the forwarder may print during an
  uninstall. About 40 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## uninstall-leaves-grok-and-antigravity-hooks.md

- Outcome: `fix spec+code`
- Assessment: You let Farhelm set up Grok or Antigravity and later uninstall it. The setup stays in those agents and
  keeps calling a program that no longer exists, in every session you start. The uninstaller's output never mentions
  this; you have to find it in the online guide. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. crates/farhelm/src/uninstall.rs (~94-240) previews "Other custom data locations, projects, agent tools and
  dependencies are untouched" and ends with "User data was retained." It names no hook files. Removing a remote host
  reports only Farhelm's data as kept (provisioning/plan.rs ~548-556, plan_uninstall 914+). The hook files are global
  and used by every session (agent_kind/persistent_hooks.rs module docs). Correction: the online uninstall guide does
  cover it since PR #4911; only the program's own output is silent. Not verified: What Grok and Antigravity do when the
  called program is missing: an error, a delay or nothing. Bucket: `other`. `other` is acceptable. `high` would fit if a
  missing program makes those agents fail or stall.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-S2GM6.
- Completion criteria: Smallest: when the files exist, have both uninstall paths name them and say how to delete them.
  Larger: delete them when they are exactly what Farhelm wrote, about 150 lines. About 60 lines, tests included. The
  rule states the behavior.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## mac-test-sweep-misses-private-tmp-hosts.md

- Outcome: `fix code`
- Assessment: This affects only people running Farhelm's tests on a Mac. The cleanup after a crashed test compares two
  spellings of the same temporary folder, decides that a leftover process is gone, and deletes its files while it keeps
  running. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. confirm_gone and
  serving_process in crates/farhelm-teststate/src/hosts.rs (~253-268, ~347) compare the socket path literally. The
  supervisor resolves its state folder first (crates/farhelm-supervisor/src/service/core.rs:6804), so on a Mac its
  processes carry /private/tmp where the harness has /tmp. The product's own rules (R-HQRVS, R-BXHPM) compare only the
  filename for this reason. R-B7SE2 allows cleanup only when no process still serves the socket. Not verified: Mac
  behavior was not run. Bucket: `other`. `other` is right: test tooling only.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Compare the resolved path as well, or compare the socket's unique filename as the product does.
  Add a test with a symlinked folder. About 25 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## two-stream-flood-test-writes-too-little.md

- Outcome: `fix code`
- Assessment: Farhelm's test tooling must read both output streams of a program so it cannot get stuck. The test for
  this writes so little that it would pass even if one stream were never read in time. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. bounds_stdout_and_stderr_floods in
  crates/farhelm-teststate/src/process.rs writes 20000 bytes to each stream. A Linux pipe holds 65536 bytes, so the
  child never blocks and the fairness documented on drain_once is not exercised. Bucket: `other`. `other` is right: test
  tooling only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Write well over 64 KiB to each stream. About 5 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## launch-test-helpers-leave-trace-slots.md

- Outcome: `fix code`
- Assessment: No effect on users. When a test run fails, its saved evidence has room for a fixed number of tests; some
  helper processes leave folders behind even when they pass, so the evidence of the real failure may be left out.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The child tests at launch.rs:3647, 3823,
  3877 and 5663 use the tracing test attribute but end by replacing or ending the process, so they never clean up their
  slot. Their launchers (launch.rs:3790, 3851, 5431-5463, 5523) do not remove the trace directory variable, while the
  established pattern does (farhelm-common files.rs:1258 and 1614). procs.rs:1890-1900 avoids tracing for exactly this
  reason. docs/test-run-evidence.md:339 confirms that only slot-000 to slot-127 are exported. Not verified: That these
  account for all the leftover slots the finding counts; the helm's tunnel test site named there was not checked. Not
  run. Bucket: `other`. other is right: maintainer tooling only.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Remove the trace directory variable in the launchers, or use the plain test attribute for the
  child tests. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## startup-refuses-supervisor-still-sweeping.md

- Outcome: `fix code`
- Assessment: You open Farhelm on a machine where a lot of leftover data has to be tidied first. The background service
  is busy and does not answer in time, so the app says it cannot start and closes, although waiting a little longer
  would have worked. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-desktop/src/lib.rs about 1510-1543, await_managed_supervisor_serving: a probe error leaves the wait at
  once through `?` instead of being retried until the deadline. One probe is bounded at 15 s
  (crates/farhelm-helm/src/provisioning/backend.rs:21, about 2877). The supervisor binds its socket and then sweeps
  before it accepts (crates/farhelm-supervisor/src/service/core.rs about 9015-9070; R-XDD1K says the same), so a probe
  can connect and time out. await_own_supervisor_answering (lib.rs about 1003-1034) does tolerate probe errors. The
  wait's tests (3346-3410) never return an error. Not verified: How often the startup sweeps take over 15 seconds on a
  real machine. Bucket: `other`. `other` holds because long sweeps look rare; `high` fits if they prove common. Not
  `highest`: opening the app again may work.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: Keep polling after a probe error until the overall deadline, bound each probe by the time left,
  and report the last error when the wait runs out. Test it with a probe that fails first. About 45 lines, tests
  included.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## supervisor-exit-reason-only-in-log.md

- Outcome: `fix code`
- Assessment: You open Farhelm and its background service stops during startup. The message only says that it exited
  with a number; the real reason is in a log file the message never mentions, so you cannot tell what to fix. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/lib.rs about 1474 and
  1530: `the managed supervisor child exited during desktop startup with {status}` is all the alert gets. The service's
  error output goes to supervisor.log (SUPERVISOR_LOG, about 1222), and no message names that file. R-X436N covers the
  failure after a downgrade, not the missing reason. Not verified: How often the service exits during startup on real
  machines. Bucket: `other`. `high` is arguable: the app may never open and does not say why. Not `highest`.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Either name the log file in the message, or also include the last error line this start wrote,
  shortened and cleaned for display. About 50 lines, tests included.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## update-installs-after-automatic-updates-off.md

- Outcome: `fix code`
- Assessment: Farhelm is fetching an update in the background when you switch automatic updates off. It keeps
  downloading and installs the new version anyway, although you just said no. Confirmed. Checked on main (`230cbcdb1`)
  by reading the code, not reproduced. crates/farhelm-desktop/src/updater.rs: the setting is last checked at 1192, and
  the install step starts at 1198. install_release (about 1414-1449) then makes three more requests of up to 60 s each
  (84) and starts the installer (run_installer, about 1519) without checking again. The tests at 1980 and 4384 switch
  the setting off before the install step, so they miss this. Bucket: `other`. `other` is right: a window of seconds to
  minutes, and the installed version is genuine. What settles it: R-CTYXR: "an automatic check whose setting is turned
  off starts no further request; one already started may finish." The comment at updater.rs:1189 agrees: "Off means no
  background install from then on".
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Pass the permission check into the install step, ask it before each request and before starting
  the installer, and end quietly when it says no. About 70 lines, tests included. Size gate: if the diff goes over about
  100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment),
  execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/app-updates-keep-choices.md`

## update-check-silent-after-app-moved.md

- Outcome: `fix code`
- Assessment: You move the Farhelm app to another folder while it is running and later choose to check for updates. The
  check ends without any message, so you cannot tell that this copy is no longer being updated. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/updater.rs:204 and 379 check the
  app's location once at start. After a move, crates/farhelm-desktop/src/installation/mod.rs:644-653 returns an empty
  snapshot, 1076-1095 turns that into a successful idle result, and 995-1012 shows nothing and clears an earlier failure
  as well. The test at about 2695-2737 checks what is shown only for its `unreadable record` case. R-MF6M5 says only
  that nothing is installed then; its Why objects to updates stopping `without a word`. Not verified: Not observed in a
  running app. Bucket: `other`. `other` is right: it takes a move while running, and nothing is lost.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Give this case its own result: a check the user asked for says that this copy was moved and can't
  be updated, an automatic one stays quiet, and neither clears an earlier failure. About 60 lines, tests included.
- Execution: planned in `plans/queue/app-updates-keep-choices.md`

## reinstall-warning-survives-automatic-check.md

- Outcome: `fix code`
- Assessment: Farhelm warned you to reinstall because it could not verify an update. A later background check finds
  nothing newer to install, yet the warning stays while an update is waiting for a restart, so you may reinstall for no
  reason. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-desktop/src/updater.rs:1177-1182: an automatic check that holds back because an update is already
  waiting returns before 1183-1188, where finding nothing newer clears the notice. A check the user starts does clear
  it. Bucket: `other`. `other` is right: a stale warning in a rare combination. What settles it: R-VJ0SC: "The warning
  stays while the app runs, until a later check verifies and installs or finds nothing newer". R-B4A43 says the same.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Do the nothing-newer check before the hold-back, or clear the notice there when nothing newer
  exists. Add a test. About 30 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and
  docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the
  item back to the maintainer.
- Execution: planned in `plans/queue/app-updates-keep-choices.md`

## unfitting-frame-reopens-maximized.md

- Outcome: `fix spec`
- Assessment: You close Farhelm maximized on a big external screen and open it later on the laptop alone. The window
  opens maximized there, although the written rule says it opens at a centered, safe size. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/window_state.rs:340-355 takes the
  maximized state from the saved record even when restore_frame (about 72-84) fell back to the default frame;
  crates/gui/farhelm-gui/src/desktop.rs:426-433 then opens maximized. The test's docstring (about 872) says the fallback
  opens `unmaximized`, but the test saves `false` (about 885), so it cannot show the difference. R-PQG7D: "restores its
  last ordinary window rectangle and maximized state only when it fits a connected display; otherwise it opens at a safe
  centered size"; its detail does not mention the maximized state. Not verified: Not observed in a running app. Bucket:
  `other`. `other` is right: no harm, one click changes it.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-PQG7D.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in the
  rule that a maximized window reopens maximized with a safe size behind it, and make the test that covers it match (a
  test-only change). No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## busy-user-check-cancels-automatic-retry.md

- Outcome: `fix code`
- Assessment: Another install of Farhelm is running, so the app is quietly waiting to try again. You check for updates
  yourself and are told to try again in a moment; from then on the app also stops its own quick retries and waits a full
  day. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-desktop/src/updater.rs:951 sets the last check time for every run, and 964-968 undoes that on a busy
  result only when the check was automatic. 923-934 then waits for the daily interval. Bucket: `other`. `other` is
  right: a delay of a day at most.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: On a busy result, keep the retry schedule whoever started the check, and add a test. About 25
  lines, tests included.
- Execution: planned in `plans/queue/app-updates-keep-choices.md`

## busy-installer-retry-not-tested.md

- Outcome: `fix code`
- Assessment: When another install is in the way, Farhelm should quietly try its update again shortly after. No check
  covers that second try, so a mistake that makes you wait a full day for the update could go unnoticed. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/updater.rs about
  2769-2810: after the changed-installation result the test asks for a check by hand before the second wake, so it does
  not prove an automatic retry. About 2824-2875: the busy installer gets one wake and an idle assert. About 2695:
  installed and latest are the same version, so the installer is never reached.
  installer_statuses_keep_floor_refusal_distinct_from_retry_and_failure (2897-2919) tests only how exit codes are
  decoded. Bucket: `other`. `other` is right: no shipped defect in this path.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: For both results, wake again without a manual check and assert that the installer runs a second
  time before the daily interval. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## waiting-update-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: With one update waiting for a restart, Farhelm should not install another in the background. One of the
  checks for this would pass even if it did, so it gives less protection than it seems to. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/updater.rs:3775-3787: after the
  automatic wake only the number of probes is asserted; the list of installs is compared only after the user's own
  check, and it would be the same had the automatic wake installed (fake installer at about 2494). Corrected: the
  property is not unguarded, because waiting_updates_keep_the_daily_metadata_schedule (about 4175) does assert that
  nothing is installed. Bucket: `other`. `other` is right: another test already covers the behavior.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert between the two wakes that nothing has been installed. About 5 lines, tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## slow-microphone-refused-after-five-seconds.md

- Outcome: `fix spec`
- Assessment: You start dictating with a microphone that is slow to wake, such as a wireless headset. If no sound
  arrives within five seconds, Farhelm reports a failure, although its written rules promise to wait up to ten minutes.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/voice.rs
  about 714-755: the five-second no-sound limit runs from the start of the recording queue, so it also applies before
  the first sound arrives. R-2P4J5 says "Each attempt to open a microphone, including a live switch, has ten minutes to
  get the first nonempty buffer", and R-22S1P says the same. Not verified: Whether any real microphone needs more than
  five seconds after the system reports that recording started. Bucket: `other`. `other` is right: no speech is lost,
  and trying again is easy.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-2P4J5, R-22S1P.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State the
  five-second limit after recording has started in the rules. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## changed-installation-refusal-claims-no-changes.md

- Outcome: `fix spec`
- Assessment: An earlier install was killed partway, and the app's own update then stops because the installation
  changed meanwhile. The line in the log says that nothing was changed, although that run first cleaned up the killed
  install's leftovers. You see only that the update is tried again later. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. installation/install.rs, Context::run: remove_own_leftovers runs before inspect and
  before the comparison, whose refusal says 'nothing was changed'. R-S32AJ (SHARED/updater-installer.md): compared
  'before changing anything ... it changes nothing and exits 75'. R-3BARK, in the same file, says that recovery comes
  before inspection. The app only logs the installer's output and treats 75 as try again later
  (farhelm-desktop/src/updater.rs:1574-1581), and only the updater passes an expectation, so the message is never on
  screen. an_update_runs_only_if_the_installation_is_as_expected has no leftovers present. Bucket: `other`. other is
  right: wording only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-S32AJ.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in
  R-S32AJ that clearing an interrupted run's leftovers comes first, together with the fix for
  installer-recovery-order-rules-contradict.md. Optionally reword the log line to 'this update changed nothing'. No code
  change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## stale-update-answer-tests-cannot-fail.md

- Outcome: `fix code`
- Assessment: Farhelm should drop an old update message once a newer check makes it outdated. The checks for this would
  still pass if that clean-up were removed, so an outdated message could come back unnoticed. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/updater.rs:955-958 is the clearing code.
  In the test at about 3991-4017 the installed version changes before the wake, so record_installed (706-710) clears the
  flag anyway. In an_old_outcome_clears… (about 3910-3922) the later check succeeds, and success clears at 995-998.
  success_clears_automatic_notices_and_manual_failures_take_precedence (3301) covers success and retained failures, not
  this line. Not verified: That removing 955-958 leaves the whole suite green; that needs a run. Bucket: `other`.
  `other` is right: no shipped defect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Make the later check fail or end busy, and leave the installed version alone, so that only the
  clearing code can remove the old message. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## asking-host-marker-test-gap.md

- Outcome: `fix code`
- Assessment: When an agent lists the user's machines, one row is marked as the machine it runs on. That is right today.
  If a later change always marked the first machine, an agent on another machine would be told it is on the wrong one,
  and no test found would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  the_production_handler_marks_the_asking_hosts_row (crates/farhelm-helm/src/agent_requests.rs:7152-7183) asks from the
  local host. Hosts are listed ORDER BY id (store.rs:8068) with the local host created first, so 'first row' and 'local
  row' are the same row. The end-to-end test (crates/farhelm/tests/e2e/agent_listing_real_stack.rs:1712) has one host.
  confined_agents_reach_only_their_own_environment (16492-16556) asks from a non-local host but lists only one row, so
  it catches 'always local' and not 'always first'. The production code compares ids: agent_host(view, origin.host)
  at 548. Correction to the suggested fix: two_host_fleet takes the remote host down (6775), so it can't ask from there;
  host_fleet (16035) keeps both connected. Not verified: That no other test catches it rests on a text search. No
  mutation was run. Bucket: `other`. other is right: test gap over correct code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: With the test fleet that keeps both machines connected, also ask from the remote one and require
  that only its row is marked. Correct the end-to-end test's description. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## upload-slot-test-never-fills-connection.md

- Outcome: `fix code`
- Assessment: Farhelm limits how many files one connection can upload at once, and a file still being saved counts. That
  works today. If saving files stopped counting, a connection could pile up unlimited unfinished uploads on the host,
  and the test that claims to prevent it would pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends (attachment_uploads.rs:1914-1983)
  opens one transfer and tests only channel reuse and a second commit. The limit is live_uploads
  (crates/farhelm-supervisor/src/service/channels.rs:146-151). The ninth-upload tests, such as
  the_upload_admission_bound_is_per_connection (1993), use only uncommitted transfers. Not verified: No mutation was
  run. Bucket: `other`. other is right: test gap over correct code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Fill the connection with eight uploads, commit one while its save is held by the existing gated
  file system stand-in, and require that a ninth is refused until that save finishes. About 45 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## upload-abort-log-untested.md

- Outcome: `fix code`
- Assessment: When pasting a file into a session fails, the log line about the aborted upload helps find out why. It is
  written correctly today. It could lose its details or vanish in a later change, and the test that claims to protect it
  would still pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  the_transfer_trail_carries_identifiers_and_byte_counts (attachment_uploads.rs:2364-2466) says it covers 'abort
  events', but its second transfer commits too few bytes and logs 'attachment upload failed at commit'. The string
  'attachment upload aborted' appears only at uploads.rs:777. The test doesn't check the channel on the published event,
  or transfer and channel on the commit failure, and its content check covers only events starting with 'attachment
  upload' although the comment says any event. The product line carries every field. Bucket: `other`. other is right:
  diagnostics only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a transfer that ends in an abort (one chunk past its declared size), check that event's
  fields, and run the content check over all events. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## impersonation-test-ignores-forwarding.md

- Outcome: `fix code`
- Assessment: An agent must not be able to act in the name of another session. Farhelm refuses this today before passing
  anything on. If a later change passed the request on first and refused afterwards, the other session could be stopped
  or renamed while the test still passed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  a_peer_may_not_ask_as_another_session (crates/farhelm/tests/e2e/agent_relay.rs:677-719) documents 'refused
  Unauthorized before anything is forwarded' but builds its handler inline and never reads `asked`. The handler records
  every request (50, 124), and a sibling test asserts it is empty (911). Not verified: No mutation was run. Bucket:
  `other`. other is right: a test gap; the product refuses correctly. It would be the most serious one here if the code
  regressed.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Keep the test's handler and require that it was never asked, also for a request that changes
  something. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## codex-nested-pending-clear-test-gap.md

- Outcome: `fix code`
- Assessment: After a user clears a Codex conversation, a second Codex started inside the first must not take the
  session over, or Restart could bring back the wrong conversation. Farhelm prevents this today. The test step for the
  moment right after a clear would pass even if it didn't. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. codex_identity.rs:1186-1204 runs nested-ephemeral after the pending clear and checks a different id,
  some supervisor verdict (assert_nested_hook_reached_supervisor accepts any, 132-139) and NotCaptured, which holds
  either way. The fixture's ephemeral child reports source 'startup' without a transcript
  (codex_conversation.rs:532-544), which report_codex_conversation refuses regardless of the pin ('no persisted root
  record'). The stronger shapes run only over a ready conversation (977-1086). Production judges the pin before it reads
  the binding (vendor/codex.rs, PinDecision::Refuse). Not verified: That no other test covers a pending clear rests on
  the finding's search, which was only partly repeated. Bucket: `other`. other is right: test gap over correct code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: While the clear is pending, run the two existing stronger nested shapes, require the refusal that
  names the pinned process, and compare the stored conversation before and after. About 40 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## download-abort-untested.md

- Outcome: `fix code`
- Assessment: When a user cancels a file download, the host stops reading the file. That works today. If cancelling
  broke, each cancelled download would keep its file open on the host until the connection ended, and the tests would
  stay green. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  paused_download_allows_control_and_abort_allows_a_fresh_read (file_downloads.rs:64-131) aborts channel 7 and starts
  channel 8, which can_begin_stream (channels.rs:122-128) admits whether or not 7 still runs.
  queued_download_bytes_cannot_enter_a_reused_channel (199-309) tolerates data and an end for 7. No other
  supervisor-side test sends an abort. The production path drops the route (channels.rs:114-116), whose Drop aborts the
  task (service/downloads.rs:28-32), and an ack for a dropped download is ignored (connection.rs:739-741), so the
  suggested probe is safe. Not verified: No mutation was run. Bucket: `other`. other is right: test gap over correct
  code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: After cancelling, grant the old download more room and require that no further data or end
  arrives for it, using a later reply as the boundary; or check directly that its task ends. About 30 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## codex-mismatch-withdrawal-untested.md

- Outcome: `fix code`
- Assessment: If a Codex session's saved file turns out to belong to another conversation, Restart refuses and Farhelm
  stops offering to resume it. That works today. If the offer stayed, the user would keep seeing a Restart that always
  fails, and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  codex_identity.rs:1481-1518 checks the Conflict refusal, unchanged notifications ('withdraws silently') and an
  unchanged generation, then restores the record and waits for Resume, which a never-withdrawn offer also meets. Nothing
  in between reads the offer. verify_codex_resume (vendor/codex.rs:15-60) does store the withdrawal, and R-816JY and
  R-GPBTV require it. Not verified: That no other Codex test covers a mismatch rests on the finding's search. Bucket:
  `other`. other is right: test gap over correct code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: After the refusal, require that the session no longer offers to resume. About 10 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## cancelled-relay-channel-test-masks-reuse.md

- Outcome: `fix code`
- Assessment: After a tunnel to a host's local server closes, Farhelm makes sure that its late data can never end up in
  a terminal or a file transfer. The end-to-end test of that promise would still pass if the protection were gone.
  Nothing is wrong today. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm/tests/e2e/tcp_relays.rs:261-340 sends relay, download, upload and attach on the same channel and checks
  only the error kind. If the relay reservation vanished from both connection.rs (relay_reserved arm) and channels.rs
  can_begin_stream, the download of the missing file 'unused' still answers InvalidRequest (downloads.rs:220-223), and
  having reserved the channel as a download (channels.rs begin_download) it makes the upload and attach fail with the
  same kind. Limits: both checks would have to go at once, and the unit test
  a_refused_relay_channel_cannot_be_reused_by_any_stream (channels.rs:223) catches the loss of the one inside
  can_begin_stream, which every handler calls. Not verified: Not run. Bucket: `other`. other is right: test gap with
  partial cover elsewhere.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Check that the refusal's message names the tunnel, which distinguishes it from the masking
  errors, or use a separate closed channel per request and a file that exists. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## drift-refusal-after-turn-could-not-run.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks of new agent versions. After a Codex update, the check that
  Stop can reach a session's commands might not run at all, and the report would say that a login is missing. That line
  is easy to skip, so a real incompatibility could go unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. execute runs codex_command_tree_probe only after base_session completed two turns
  (crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:25-35), yet every check in the probe passes turned=false
  (:352, :380, :496, :513, :535, :536). refusal() then turns any login marker, such as "invalid api key", into COULD NOT
  RUN (mod.rs, refusal). In capture_timing_hooks.rs the hooks-off half also starts at false after the hooks-on half
  completed a turn; its submit() hard-codes false. docs/harness-drift-tests.md limits this verdict to before "the case's
  first successful turn". The probe uses a dummy key and needs no login. Not verified: Whether a current Codex shows
  such a marker with the dummy key. Bucket: `other`. `other` is right: the harm stays in opt-in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Pass true throughout the Codex probe, and pass whether the hooks-on half completed a turn into
  the hooks-off half. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## codex-retirement-notice-read-as-composer.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks of new agent versions. When Codex announces that the test
  model is being retired, it asks whether to switch. Most checks take that question for the normal prompt, type into it
  in the maintainer's own Codex, and report a misleading failure. One check reports success. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The Codex readiness cues include "use existing model"
  (crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:226), so Terminal::ready accepts the notice. Only
  model_selection.rs looks for it afterwards (:118, :155-178). check_tracked_restart, conversation_rotation,
  named_conversation, permission_modes and subagent_rejection go on to type. For Codex YOLO, check_mode ends right after
  ready, since Codex has no footer reader and the mode is not Custom, so it prints "permission mode confirmed"
  (permission_modes.rs:91, 125-145). docs/harness-drift-tests.md, "Reading the result", names this notice as a COULD NOT
  RUN case. I checked these callers and not each of the others the finding lists. Not verified: Whether a typed digit
  chooses an option in that menu, and what Codex would then save. Bucket: `other`. `other` is right: the harm stays in
  opt-in maintainer tooling. The most that could change is a saved model choice.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Make the shared readiness step return COULD NOT RUN while a known vendor question is up before
  the first turn, and let model_selection use it. The Claude question in claude-bypass-question-typed-into.md fits the
  same step. About 50 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## drift-stops-agent-mid-turn.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks of new agent versions. Four checks stop the agent as soon
  as its answer appears, while it may still be finishing. The restarted agent can then look broken, and the maintainer
  chases a fault that does not exist. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  check_tracked_restart waits for rest before Stop and says why: Codex 0.175.0 resumed an interrupted turn without the
  footer the checks wait for (crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:1432-1441, added by acad64cd8,
  #5793). The same wait is missing before Stop in conversation_rotation.rs:1209 (seed and wait_for_capture return
  first), named_conversation.rs seed_capture and check_without_capture, initial_prompt.rs check_restart and
  permission_modes.rs check_custom_restart. A search for wait_until_settled finds callers only in mod.rs, the rotation
  command step and subagent_rejection.rs. Not verified: Whether current agent versions still end the turn noticeably
  after the reply. Nothing was run. Bucket: `other`. `other` is right: the harm stays in opt-in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Call the existing wait before Stop in those four files. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## goose-permission-drift-unverified.md

- Outcome: `fix code`
- Assessment: You start Goose in a mode that asks before acting. If a Goose update renamed that setting, Goose could
  stop asking. The maintainer's live check would still say the mode is confirmed, because it looks only at the command
  Farhelm wrote and never at Goose. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  check_mode compares the mode's words with the compiled command before any process exists
  (crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs:122-127) and then waits for the prompt. Goose
  has no footer reader and offers no custom flags (LaunchHarness::offers_permission), so nothing else runs before
  "permission mode confirmed" is printed (:91). Goose's mode is an environment assignment, which a program that no
  longer reads it would ignore silently. Codex, OMP and Antigravity YOLO also get no footer check, but an unknown flag
  normally makes those programs refuse to start. Not verified: Whether Goose shows its mode on screen, and what it does
  with a value it does not know. Bucket: `other`. `other` is right. If a Goose release were shown to ignore the setting,
  that product bug would be `highest`; nothing here shows it.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Smallest: check the assignment in the running process, and stop calling the mode confirmed when
  the agent itself showed nothing. Better, if Goose shows its mode: require that text. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## new-permission-mode-guard-test-gap.md

- Outcome: `fix code`
- Assessment: If Farhelm offered a new approval mode for an agent, a test is meant to insist on a live check that the
  agent honors it. The test would stay green, so the mode could ship unchecked. Nothing is missing today. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  permission_modes_cover_agents_with_permission_choices
  (crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs, "New permission choices must get a deliberate
  drift case") checks that the listed modes are offered, but never that the offered modes are listed. modes() matches on
  the agent only. Comparing offers_permission and omitted_permission (crates/farhelm-proto/src/launch.rs:623, 827) with
  modes() shows that the unlisted modes are only the ones an agent uses by default: Guarded for Codex, OMP and
  Antigravity, and YOLO for Goose. Bucket: `other`. `other` is right: only a test is affected and the shipped code reads
  correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: For every offered mode, require a listed case unless it is the agent's default mode. About 12
  lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## claude-bypass-question-typed-into.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks. On a machine where Claude never ran without permission
  checks, Claude asks once whether to accept that. The check would type its test message at the question, which could
  accept it on the maintainer's behalf or end Claude with a misleading failure. Partly correct. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The missing guard is confirmed. subagent_rejection.rs launches
  Claude in YOLO mode with the real configuration (execute). Terminal::ready accepts any "❯" as Claude's prompt
  (crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs, profile). trust_answer handles only trust questions
  (:582-612). seed_parent then types a prompt with a random label (subagent_rejection.rs:652-665), and type_text sends
  the text before it looks for an echo. The vendor half was not confirmed here. The file records that the installed
  2.1.357 contains the question's text. Not verified: Whether this launch shows the question, whether its options carry
  that mark, and whether a typed digit answers it. Bucket: `other`. `other` is right for opt-in tooling. Accepting a
  safety warning unasked is its worst case, and that route is not established.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Recognize the question in the shared readiness step and report COULD NOT RUN, together with
  codex-retirement-notice-read-as-composer.md. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## codex-trust-drift-outside-git.md

- Outcome: `fix code`
- Assessment: You tell Farhelm to trust a project folder when it starts Codex. The maintainer's live check of that
  choice uses an empty folder that is not a git project. If Codex never asks about such folders, the check would pass
  even if Codex ignored your choice. Unresolved. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  check_launch uses the fixture's plain folder
  (crates/farhelm/tests/e2e/real_agent_capture/drift/workspace_trust.rs:41). screen_status.rs:193-194 says "Codex asks
  only about a git repository". Other evidence contradicts that: the capture script starts Codex in a plain temporary
  folder with no git setup (scripts/capture-agent-screens.py:687, 1039), and the saved 0.159.0 screen shows the question
  for /tmp/fhc-xxxxxxxx/codex (crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-trust.txt). The
  untrusted half of the same case also gets a folder-access screen in a plain folder. The finding is therefore probably
  wrong for older Codex versions; newer ones are open. Not verified: Whether the installed Codex asks in a plain folder
  that has no trust entry. One start with an empty private Codex folder would settle it. Bucket: `other`. `other` is
  right: the harm stays in opt-in maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Run the trusted launch in a new git project, as the other checks do. That holds whichever way
  Codex behaves. Also correct the comment in screen_status.rs if it is wrong. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## codex-status-drift-answers-model-menu.md

- Outcome: `fix code`
- Assessment: This affects only the maintainer's live checks of new agent versions. If Codex rewords its model menu, the
  check does not recognize the open menu and keeps pressing Enter. That picks a model in the maintainer's own Codex, and
  the report then blames a lost key. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  command_overlay opens the menu through submit
  (crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs:740-743), which presses Enter up to six times
  while the screen reads as an idle prompt (:597-620). The reader knows the menu only by "Select Model and Effort" plus
  "esc back" (crates/farhelm-supervisor/src/agent_kind/screen_reader.rs, CodexReader::read); otherwise a last row
  starting with the marker and followed by indented rows counts as the input box (codex_has_composer, :1261).
  submit_once's own comment names the hazard but only Muse's dialogs use it. The menu step runs after a finished turn,
  when the startup window that drops Enter is over. Not verified: Whether Codex saves the chosen model outside the
  session, and that a reworded menu has exactly this shape. Bucket: `other`. `other` is right: the harm stays in opt-in
  maintainer tooling.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Open the menu with the single-press helper. About 5 lines, tests included.
- Execution: planned in `plans/queue/tests-real-agents.md`

## mouse-mode-forwarding-untested.md

- Outcome: `fix code`
- Assessment: Programs in a terminal can ask to receive clicks and drags. If a later change stopped Farhelm from passing
  that on, clicking inside such a program would do nothing or select text instead, and no test would notice. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. grid_output.rs:537-556 maps the mode correctly
  today. Outside the app, a search for MouseMode and MouseReporting finds expectations only of Off
  (grid_output/tests.rs:67, proto grid_tests.rs:1667 and 1722), the input direction (grid_input/tests.rs) and the
  emulator's own modes (farhelm-terminal-emulator/tests/modes.rs:80-124). No test starts the mouse-modes fixture
  (farhelm-fixtures/src/fake_agent.rs:2374). The app's reattach test says that the supervisor's half is the supervisor's
  to test (gui terminal/attached/tests.rs:9509). Bucket: `other`. other is right for a test gap.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: One unit test that turns each mouse mode on in an emulator and checks the state sent to the app.
  Leave out the end-to-end reattach check, and remove the unused fixture or keep it for later. About 25 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## agent-relay-fixture-unused.md

- Outcome: `fix spec+code`
- Assessment: Nothing goes wrong in the app. The rules say there is a test in which an agent started by Farhelm reads
  its start-up hint, reads the manual and copies itself to another machine, but no such test runs. Someone relying on
  that text would think the whole chain is checked when only its separate steps are. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. A git grep for agent-relay, CLONED:, flood-gated, mouse-modes and
  report-conversation outside lore, plans, frozen specs and the queue finds only the fixture itself
  (crates/farhelm-fixtures/src/fake_agent.rs:472, 508, 542ff; main.rs:85) and R-1W173 (crates/INTERNALS.md:60, 205). No
  test starts the script. R-1W173 is enforced by review only. The separate steps are covered by hook_identity.rs,
  agent_relay.rs and agent_listing_real_stack.rs, as the finding says. Not verified: Whether any other coverage gap
  follows from the missing end-to-end path was judged by search only. Bucket: `other`. other is right: no user effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec+code`. Rules to change: R-1W173.
- Completion criteria: Remove the agent-relay script with its helpers and R-1W173 (mostly deletion). The alternative is
  one Rust end-to-end test that drives the script, which is more work. About 380 lines, tests included. The rule states
  the behavior.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## restart-seed-wait-untested.md

- Outcome: `fix code`
- Assessment: When a user restarts an agent, Farhelm waits briefly so that what the old agent printed while stopping
  stays in the terminal's history. That works today. If the wait were dropped, those last lines could sometimes go
  missing, and the tests might all pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  The wait is restart_seed (crates/farhelm-supervisor/src/service/core/host_restart.rs:464-495, SEED_SETTLE at 127).
  R-E956A cites the_seed_can_hold_what_the_old_program_printed_as_it_stopped (host_relaunches.rs, near 1786), whose own
  doc says 'not that the wait is what keeps them', and a_restart_seed_holds_the_history_and_gives_the_emulator_back
  (tests/host_terminals.rs:5217), which calls history_seed directly. a_stop_during_a_restarts_seed_refuses_it_promptly
  (5545) goes through Restart but asserts only the refusal. The stand-in host has kill_child, output and exit controls
  (hosts/terminal/test_host.rs:146-213). Not verified: That no further test exists rests on a search. Detecting that the
  Restart is waiting, without a new hook in production code, looks possible but was not worked out. Bucket: `other`.
  other is right: test gap over correct code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: With the existing stand-in terminal, start a Restart, end the program, send the last output and
  the exit notice only once the Restart is waiting, and require that output in the new terminal's history. Discard if it
  needs a new hook in production code. About 75 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## delete-unreadable-host-record-untested.md

- Outcome: `fix code`
- Assessment: When the file that says which processes belong to a session is damaged, deleting that session must refuse
  instead of leaving a running agent behind with nothing listing it. It does refuse today, but a later change could
  break that without any test noticing. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-supervisor/src/service/session_hosts.rs:430-445 reads each launch record with `?`, so an undecodable
  one fails the Delete, as R-M9NRD asks. The only test with an undecodable terminal record is
  an_unreadable_launch_record_leaves_its_session_unavailable (service/core/tests/host_terminals.rs:2360), which never
  deletes. The other users of tab_host_record_path there (2778, 3440, 3599, 5103) work with valid records. R-M9NRD names
  review as part of its enforcement. Not verified: No mutation was run to show that the suite stays green. Bucket:
  `other`. `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test that corrupts the agent's record, deletes, and checks that the Delete is refused and
  the session row stays; repeat for a shell tab's record. About 50 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## tab-input-duplicate-delivery-test-gap.md

- Outcome: `fix code`
- Assessment: You type a command into a session's shell tab. If a later mistake also sent it to the coding agent, the
  test that promises to catch this would still pass. Nothing is wrong today. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/farhelm/tests/e2e/terminal_tabs.rs:1408-1464: the tab is sent "printf
  'FORTHE%sONLY\\n' TAB", and the agent's transcript is checked only for FORTHETABONLY, which appears only after a shell
  runs printf. The agent stand-in echoes its input, so a copy would show as the literal FORTHE%sONLY. The other
  direction is sound (the text is sent literally). Input delivered to the agent instead of the tab is caught, as the
  finding says. Not verified: Not run. I found no other end-to-end test of duplicate delivery, but searched by text
  only. Bucket: `other`. other is right: test gap, no product defect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Also assert that the agent's transcript does not contain the command as it was typed. About 5
  lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## tab-delete-race-tests-miss-hosts.md

- Outcome: `fix code`
- Assessment: You delete a session just as one of its terminal tabs is opening or closing. If a later mistake left that
  tab's background terminal process running on the host forever, the tests written for exactly this moment would still
  pass. Nothing is wrong today. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm/tests/e2e/tab_lifecycle_edges.rs:14-28 polls only marked_pids; the open race (683 on) promises 'no row,
  no tab host, and no marked process' but checks the list and marked processes; the close race (746 on) checks marked
  processes only. R-DCQ1C says a host 'carries no session marker, so marker sweeps and scope kills do not reach it', so
  a leftover host is invisible to both. host_processes_in(state) exists (host_creates.rs:96-118) and finds hosts by
  their socket path. The open race ignores the losing open's error; the close race requires NotFound. Delete without a
  race is covered by the tests R-DCQ1C lists. Not verified: Not run. I did not check how a launch record could be
  asserted. Bucket: `other`. other is right: test gap, no product defect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: In the shared cleanup wait, also require that no terminal host of the test's state directory is
  left, and assert that a losing open reports the session as gone. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## displaced-client-input-test-gap.md

- Outcome: `fix code`
- Assessment: You open a session in a second Farhelm window, and the first one must no longer be able to type into it.
  Farhelm enforces this. The tests that say they prove it never send the old window's typing, so removing the check
  would go unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The three tests
  (crates/farhelm/tests/e2e/session_lifecycle.rs:389, :2045, :2089) type through a helper that calls send_grid_input,
  which refuses locally once the client was told it lost the terminal (crates/farhelm-helm/src/client.rs:4324-4328), and
  the helper then returns silently (crates/farhelm/tests/e2e/harness.rs, send_keys). The shipped check is right
  (crates/farhelm-supervisor/src/service/connection.rs:533-553), and so is the one for directly integrated agents
  (service/direct_stream.rs:365-383). In the supervisor's own tests the raw peers send input only as the current holder;
  the takeover test there covers only pausing (service/core/tests/host_terminals.rs:4555). Not verified: That the tests
  pass with the check removed was reasoned from source, not run. Bucket: `other`. `other` is right: only a test is
  affected and the shipped code reads correct. The check it leaves unprotected is security-relevant.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: In the supervisor's suite, let a raw peer that lost a takeover send typing, on the same
  connection and on another one, and require that the terminal receives nothing. Do the same for a directly integrated
  agent. Correct the three tests' docs. About 110 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## displaced-client-resize-test-gap.md

- Outcome: `fix spec+code`
- Assessment: You open a session in a second Farhelm window. A late size change from the first one must not rearrange
  the text in the second, and it does not. The two tests for this would still pass if that protection were removed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Both tests
  (crates/farhelm/tests/e2e/session_lifecycle.rs:1643, :1693) say that deleting the check makes them fail. By the time
  they send the late resize, the old client has answered the takeover with a detach
  (crates/farhelm-helm/src/client.rs:2350-2378, release_upstream at 2594), the supervisor has dropped the channel's
  route (service/handlers.rs:3315-3317), and handle_resize returns before the ownership check (handlers.rs:2298-2301;
  check at 2343-2345). R-0BN45 cites the first test; its other cited test concerns the attaching client's own size. Not
  verified: The order rests on a spawned task that the tests give a full round trip. Nothing was run. Bucket: `other`.
  `other` is right: only a test is affected and the shipped code reads correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix spec+code`. Rules to change: R-0BN45.
- Completion criteria: Send the late resize from the raw peer proposed in displaced-client-input-test-gap.md, which does
  not answer the takeover, and cite that test in R-0BN45. About 45 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## process-tree-tests-pass-on-hangup.md

- Outcome: `fix code`
- Assessment: Stop and Delete must end everything an agent started, and they do. The two tests named as proof would pass
  even if Farhelm ended only the agent, because the system ends those particular child processes by itself. Other tests
  do prove the promise, but someone could remove them while trusting these. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. stop_kills_the_whole_process_tree
  (crates/farhelm/tests/e2e/session_lifecycle.rs:3037) and delete_kills_the_whole_process_tree (:3719) use a fixture
  whose child does not ignore the hangup (crates/farhelm-fixtures/src/fake_agent.rs:314), then poll for up to 15
  seconds. The fixture's own comment beside it describes that hangup (:316-320). R-5FYAM, R-6EZDQ, R-B6ZV0 and R-W1MDY
  cite them. Real proof exists in crates/farhelm/tests/e2e/host_terminals.rs:
  stop_kills_a_host_agents_tree_and_leaves_the_host_showing_its_screen and delete_guards_roots_and_ends_a_host_agent,
  both with a grandchild that ignores the hangup. The wrapper test (crates/farhelm/tests/e2e/wrapper_launch.rs:826) has
  the same weakness. Not verified: Not run against a Stop that ends only the agent. Bucket: `other`. `other` is right:
  only a test is affected and the shipped code reads correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Make the fixture's child ignore the hangup, which strengthens all three tests at once, and
  correct their docs. The alternative is to cite the two stronger tests in the rules. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## startup-failure-excerpt-check-inert.md

- Outcome: `fix code`
- Assessment: Your shell fails before the agent starts, and Farhelm keeps an explanation that quotes the shell's last
  output. It must stay after the terminal is gone, and it does. The test's last step only reads the same saved text
  twice, so it adds no protection. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  an_unscoped_login_shell_startup_failure_classifies_as_error (crates/farhelm/tests/e2e/session_lifecycle.rs:5105)
  asserts the stored error, ends the terminal and asserts the same stored value again. end_agent_terminal only waits for
  the runtime to see the terminal gone (crates/farhelm/tests/e2e/harness.rs:2026), and no background observer runs in
  these tests, so nothing could rewrite the row in between. The first read does show that the text is saved. The line
  numbers in the finding moved by about 80. R-J7NRA cites the test for the classification, which it does check. Bucket:
  `other`. `other` is right: only a test is affected and the shipped code reads correct. Low end.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: After ending the terminal, run the existing observation helper and check the listed status as
  well as the stored one. About 12 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## default-launch-flag-test-misses-bypass.md

- Outcome: `fix code`
- Assessment: You start Claude or Antigravity with default choices, and Farhelm must not add options you did not pick.
  It does not. The test for this has a list of forbidden options that lacks the one that turns off all permission checks
  for these two agents. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The list at
  crates/farhelm/tests/e2e/structured_launches.rs:1105-1117 has --model, --effort, --yolo, --force, --always-approve and
  Codex's effort setting. assert_forwarded in the same file names --dangerously-skip-permissions for Claude and
  Antigravity, -m for Codex's model and --reasoning-effort for Muse, and none of them is listed. The test builds the
  command itself, so only something the supervisor added could go wrong here. Compiler tests cover the command the app
  composes. Bucket: `other`. `other` is right: only a test is affected and the shipped code reads correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the three missing options to the list. About 5 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## structured-launch-test-never-restarts.md

- Outcome: `fix code`
- Assessment: You pick a model, effort and permissions, and a restart must keep them. Tests cover that for Claude and
  Codex. The test whose name promises it for more agents only checks refused restarts, so a loss for Muse, Grok or
  Antigravity could slip past the end-to-end tests. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. structured_launches_forward_to_ready_processes_and_survive_a_fresh_generation
  (crates/farhelm/tests/e2e/structured_launches.rs:1078-1236) only calls assert_restart_refused; its "generation 2" is
  the fixture's launch counter across two sessions. Real restarts with choices exist for Claude (restart_with_resume.rs,
  restart_with_claude_yolo_updates_live_and_future_restarts) and Codex (restart_onto_codex_thread, :1362). The
  supervisor unit test helm_shaped_launches_get_the_restart_the_helm_composed_for, cited by R-72T7N, covers composed
  restart commands. Not verified: Whether that unit test covers every setting for Muse, Grok and Antigravity; I did not
  read it in full. Bucket: `other`. `other` is right: only a test is affected and the shipped code reads correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Smallest: rename the test and correct its description and the module header. Larger: restart real
  Muse, Grok and Antigravity sessions, about 100 lines. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## omp-permission-test-checks-helper.md

- Outcome: `fix spec+code`
- Assessment: You choose how freely the OMP agent may act, and Farhelm passes that on. The specification names three
  tests as proof. One of them checks only the test suite's own helper and expects a looser default than Farhelm has, so
  a reader would believe in protection it does not give. The other two tests are real. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. R-Z7D9B (CONTRACT/harness-omp.md) cites
  omp_approval_mode_witness_rejects_wrong_shapes, which only passes literal strings to the file's own assert_forwarded
  (crates/farhelm/tests/e2e/structured_launches.rs, end of file). That helper treats an omitted permission as yolo,
  while the product's default is Guarded (crates/farhelm-proto/src/launch.rs:623-638) and compiles to
  `--approval-mode write` (crates/farhelm-helm/src/launches.rs:3469-3472). The fixture creates no `omp` program, so no
  test in the file launches OMP. A comment in the fixture says it builds supervisor inputs and that compiler tests prove
  the rest. Bucket: `other`. `other` is right: only a test is affected and the shipped code reads correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix spec+code`. Rules to change: R-Z7D9B.
- Completion criteria: Drop the citation, and correct the helper's default and Guarded cases or remove its unused OMP
  parts with the self-test. Launching a fake OMP per mode would be the larger alternative. About 25 lines, tests
  included. The rule states the behavior.
- Execution: planned in `plans/queue/tests-real-agents.md`

## restart-with-refusal-liveness-untested.md

- Outcome: `fix code`
- Assessment: You restart a working agent with changed settings, and Farhelm refuses the change. Your agent must keep
  running, and it does. If a later change stopped the agent first and refused afterwards, you would lose the running
  agent and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  assert_restart_with_refused (crates/farhelm/tests/e2e/restart_with_resume.rs:588-622) allows stopping the agent but
  compares only the error and the launch settings, for all three of its callers. The code is right:
  restart_session_named makes these refusals (crates/farhelm-supervisor/src/service/core.rs:13655-13695) before it stops
  anything (stop_live_agent at 13851). R-8J5JV requires the refusal "before anything is stopped" and cites one of these
  tests; its other two citations are a pure function and a directly integrated agent. The neighboring test for an
  invalid launch does check that the agent lives. Not verified: That no other test covers these refusals rests on the
  reviewer's search and mine, not a full read of the suite. Bucket: `other`. `other` is right: only a test is affected
  and the shipped code reads correct. The regression it would miss would itself be `highest`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: In the shared helper, compare the agent's process and launch generation before and after, and
  require the session to list as live. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## reboot-retry-identity-unchecked.md

- Outcome: `fix code`
- Assessment: If the machine reboots while a session is being created, retrying brings up the same session already in
  the list, with any name the user gave it. That works today. If the retry made a new session instead, the test that
  promises this would still pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  a_reboot_does_not_turn_a_never_launched_intent_into_a_created_one (create_idempotency.rs:868-945) documents 'under the
  same identity' but reads the stranded id only for its status, then checks a live agent and a single row. The takeover
  keeps id, title and creation time (store.rs, restart_pending_launch). The crash case without a reboot does compare the
  ids (703-719). Not verified: That no other test retries after a reboot rests on the finding's search by name. Bucket:
  `other`. other is right, at the low end.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Keep the stranded session's id and require that the retry returns the same one. About 8 lines,
  tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## ambient-tab-marker-test-inert.md

- Outcome: `fix code`
- Assessment: You run Farhelm inside a Farhelm terminal tab and press Stop on a session of the inner one. Its agent must
  end, and it does. If a later change let such an agent survive Stop, the end-to-end test written for this case would
  still pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The test
  (crates/farhelm/tests/e2e/marker_model.rs:29-103) puts a foreign tab label into the launch environment, but the launch
  shim removes it before the agent starts (scrub_preparation_authority,
  crates/farhelm-supervisor/src/launch.rs:2518-2527), and the test never checks the agent's environment. The unit test
  each_sweep_target_claims_exactly_what_its_operation_promises (service/sweep.rs) covers the selection rule, so R-2YZEB
  keeps real cover. The second half also holds: stopping_a_wrapper_session_reaps_the_wrapper_and_the_agent
  (crates/farhelm/tests/e2e/wrapper_launch.rs:826) can pass without the descent it describes, because its processes
  carry the session's label and the kernel hangs up the same process group. Not verified: Neither test was run against a
  broken sweep. Bucket: `other`. `other` is right: only a test is affected and the shipped code reads correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Give the existing decoy process this session's agent label plus a foreign tab label and require
  Stop to end it, and correct the docs of both tests. The wrapper half is mostly repaired by the fixture change proposed
  for process-tree-tests-pass-on-hangup.md. About 45 lines, tests included.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## exit-code-classification-untested.md

- Outcome: `fix code`
- Assessment: If a program starts and then ends with an unusual exit code, Farhelm shows the session as ended, not as
  failed to start. That works today. The test for this looks before Farhelm has made that decision, so a mistake that
  showed such sessions as failed could ship unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. exec_that_succeeds_and_exits_126_or_127_is_exited_never_error (launch_sentinel_error_status.rs:226-256)
  only polls the listing through wait_for_exit_code (harness.rs, near 1826). list_all never reads launch artifacts
  (service/listing.rs:90-92), and in-process tests 'must explicitly observe exits and launch failures' through
  reconcile_for_test (core.rs:17616-17628), which this test never calls.
  missing_opencode_only_exits_once_the_model_guard_runs checks a 127 with it, per the finding, and no 126 test was
  found. The first check in a_stale_generation_zero_sentinel_cannot_taint_generation_one
  (restart_under_concurrency.rs:422) has the same weakness, but the check after its reload is real. R-158VX, R-0WZW2 and
  R-HWJTJ cite the first test. Not verified: No mutation was run. Bucket: `other`. other is right: test gap over correct
  code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Run the supervisor's reconciliation step after the exit and then check both the listed and the
  stored result. Add the same call before the weaker check in the restart test. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## stop-annotation-race-test-inert.md

- Outcome: `fix code`
- Assessment: When a user stops a session, Farhelm keeps saying the user stopped it, even if it notices the exit midway.
  That works today and other tests cover parts of it. The test written for that overlap can no longer create it, so a
  mistake there could slip through. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  a_list_polling_through_a_stop_never_erases_the_annotation (boot_id_durable_outcome.rs:594-646) runs listings beside a
  Stop. list_all (service/listing.rs:88-94) never commits outcomes, and in-process tests start no ticker
  (reconcile_for_test's doc, service/core.rs:17616-17628). R-V9P78 cites the test as enforcement. The agent-command test
  asserts the annotation under a live ticker (near agent_listing_real_stack.rs:2056) but doesn't force the overlap. The
  transition-table cover in store.rs is taken from the finding. Not verified: Whether reconciling in the loop reliably
  lands between Stop's intent and its completion; it makes the overlap possible, not certain. Bucket: `other`. other is
  right, at the low end.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Have the concurrent task also run the supervisor's reconciliation step on each turn, and correct
  the description, which names listing as the observer. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## tab-marker-scrub-untested.md

- Outcome: `fix spec+code`
- Assessment: Farhelm labels the processes it starts so that Stop can tell an agent from a terminal tab, and it removes
  the wrong label when a tab opens. If that removal disappeared, no test would fail. No harm to a user was found if it
  did. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-17VA6 cites
  the_marked_decoy_scrubs_inherited_kind_markers_from_its_child (crates/farhelm/tests/e2e/marker_model.rs:152) and
  sleeper_command_scrubs_ambient_markers_but_keeps_declared_ones (crates/farhelm-supervisor/src/procs.rs:1864). Both
  inspect test-only command builders. The agent half has an uncited test (launch.rs:4860, assertion at 4905). The tab
  half is exec_tab_shell (launch.rs:2375-2386). The test R-KEMQY cites checks only the helper's arguments
  (launch.rs:4971), and a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder
  (crates/farhelm/tests/version_lock_forwarder.rs) runs the real helper from a cleared environment and does not report
  this label. Bucket: `other`. `other` is right: only a test is affected and the shipped code reads correct. Low end.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix spec+code`. Rules to change: R-17VA6.
- Completion criteria: In the forwarder test, set the agent label in the child's environment and have the stand-in shell
  report it as unset. Cite that test and the launch.rs unit test in R-17VA6 instead of the two helper tests. About 15
  lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/tests-end-to-end.md`

## restart-annotation-test-never-records-exit.md

- Outcome: `fix code`
- Assessment: You stop a session, restart it, and the new run ends by itself. Farhelm must not say that you stopped it,
  and it does not. The test's last step never runs the code that records how the new run ended, so it could not catch
  that mistake. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  stop_then_restart_then_natural_exit_carries_no_stale_annotation
  (crates/farhelm/tests/e2e/restart_under_concurrency.rs:490-554) polls the list after the second run ends and never
  records the exit. In-process tests run no background observer (reconcile_for_test's docs,
  crates/farhelm-supervisor/src/service/core.rs:17615-17631), and a dead terminal whose stored outcome is not an exit
  always lists without a note (service/status.rs, the `_ => (None, None)` arm). The store tests cover the generation
  check and the clearing. Bucket: `other`. `other` is right: only a test is affected and the shipped code reads correct.
  Low end.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Record the exit with the existing test helper once the second run has ended, then check both the
  list and the stored outcome. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## vanished-directory-restart-liveness-untested.md

- Outcome: `fix code`
- Assessment: Your agent is running and its folder gets deleted or replaced. If you press Restart, Farhelm must refuse
  and leave the agent running, and it does. If a later change stopped the agent first, you would lose one that cannot be
  started again, and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  Restart checks the folder at crates/farhelm-supervisor/src/service/core.rs:13750-13762, before the consent check
  (:13817) and the stop (:13851). Both tests stop the session first and restart without consent to stop:
  a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation
  (crates/farhelm/tests/e2e/restart_with_resume.rs:1083) and a_repointed_working_directory_refuses_the_restart
  (crates/farhelm/tests/e2e/restart_under_concurrency.rs:283). With the checks moved behind the stop, both would still
  pass. R-2S528 says "The session itself remains, and Delete still works"; the cited tests do not delete afterwards. Not
  verified: The search for other tests was by text. Bucket: `other`. `other` is right: only a test is affected and the
  shipped code reads correct. The regression it would miss would itself be `highest`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test with a live agent and consent to stop: delete the folder, and separately repoint it,
  expect the refusal, and require the same process and generation. Delete the session at the end. About 80 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## reboot-launch-error-test-outdated.md

- Outcome: `fix code`
- Assessment: An agent never starts, and then the machine reboots. Farhelm must show the launch error and not
  "interrupted", and it does. The test and two code comments say a wrong order of steps would hide the error for good,
  which is no longer true, so a future change could be based on a false explanation. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The docstring at
  crates/farhelm/tests/e2e/launch_sentinel_error_status.rs:170-180 says an Interrupted row is "immune to
  reclassification". The reload loop (crates/farhelm-supervisor/src/service/core.rs:7612-7655) reads the launch-failure
  file again for every outcome that sentinel_could_still_apply accepts, which includes Interrupted
  (service/launch_artifacts.rs:293-302), and the store test
  a_sentinel_reclassifies_a_row_already_recorded_as_inferred_exited_or_interrupted (store.rs:12653) shows that the store
  accepts it. The same outdated claim stands at core.rs:7291-7299 and in record_boot's docs (store.rs:6970-6980). The
  finding's line numbers in core.rs moved by about 130. Not verified: That the test still passes with an empty override
  map was reasoned from source, not run. Bucket: `other`. `other` is right: only a test is affected and the shipped code
  reads correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Correct the test's docstring and the two comments to say what the order does buy (one atomic
  write, so no crash can leave the row Interrupted until the next startup). Checking the order itself with the existing
  fault point would be a separate, larger test. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## cosmic-paste-skips-files-with-brackets.md

- Outcome: `fix code`
- Assessment: On Linux with the COSMIC desktop's file manager, you copy several files and paste them into a session. Any
  file with a square bracket, ^ or | in its name, such as photo[1].png, is left out and nothing says so. If it was the
  only file, its path on your own computer is typed in as text instead. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:577-601 rejects a line on
  any parser notice except the missing double slash. In url 2.5.8 (the locked version) src/parser.rs:1704-1741 raises
  NonUrlCodePoint for [ ] ^ |, while the same crate writes those characters unescaped into file URLs
  (SPECIAL_PATH_SEGMENT, parser.rs:20-42; lib.rs:2948-2976). Rejected lines vanish in parse_file_uri_list (563-573)
  without a log; an empty list makes read_payload (438-465) go on to the image or text. Drag and drop
  (client.rs:3021-3031) parses the same list with the plain parser and accepts these files. The clipboard test (121-149)
  has no such name. By the same parser code, any program that builds the list with this crate is affected, not only
  COSMIC's file manager. Not verified: That COSMIC's file manager builds its list this way (the reviewer read its
  source; not looked up again), and the behavior on a real desktop. GNOME's and KDE's escaping rests on the reviewer's
  account. Bucket: `other`. `other` fits: one desktop environment, nothing stored is lost. The silence is the strongest
  argument for a higher place within it.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Reject only the notices that mean a repaired or damaged address (a remote host before a drive
  letter, a bad percent escape) and ignore the one about unusual characters. Add a bracketed name to the existing test,
  and update the patch file. About 25 lines, tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## cleared-scrollback-moves-selection.md

- Outcome: `fix code`
- Assessment: You clear a terminal, select some lines, and then new output scrolls the screen for the first time. The
  highlight jumps to other lines or disappears. If you were still dragging, or press copy again, you get text you didn't
  select, or nothing. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. With no scrollback
  the app numbers the screen from 0 (grid-model lib.rs:485-487), and a reset forgets the number (HistoryReset arm). The
  host numbers the next scrolled line by all lines ever scrolled off: the count survives an erase (vendored test
  history_counters: 17 after CSI 3 J), and read_within starts at base + scrolled - held (grid_output.rs:720-795).
  history_messages sends nothing for no lines (grid_output.rs:979-1009), so the app never learns the number until a line
  arrives. The terminal view drops a selection only on resize, history reset or screen switch (terminal.rs sync;
  viewport.rs synchronize), so on the first append it keeps old numbers that now name other rows, or trim_before drops
  it. A terminal that never had scrollback is not affected (the count is 0). Ordinary shell clear erases scrollback too.
  The copy made when a finished drag was released is right; only a held drag or a later copy is wrong. Not verified: Not
  run. Bucket: `other`. other fits: nothing is lost and the highlight visibly moves.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: After a reset, and on attach with no scrollback, have the host send an empty scrollback message
  that carries the next line's number; the app already accepts one. Or have the app drop the selection when the
  numbering first becomes known. About 45 lines, tests included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## dot-lookalikes-missing-from-table.md

- Outcome: `fix spec`
- Assessment: A malicious program writes a well-known site's name with a foreign character that resembles a full stop,
  on a link that goes elsewhere. Hovering it gives no warning about the mismatch, but still shows the real destination.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. fold.rs lookalike() maps only U+3002,
  U+FF0E, U+FF61 and U+2024 to a dot. U+A4F8 is a letter, so the whole text is one label without a dot; U+0701, U+0702
  and U+06D4 split it into plain words. qualify() then finds no address and nothing is compared. With a scheme in front
  the address is found and warns. Not verified: How much each character resembles a full stop in the app's font. Bucket:
  `other`. other fits: the hover shows the real host.
- Decision: One question settled 39 findings: "Can these be dropped as wrong, or as already decided?" The maintainer
  picked no option and wrote "Go with the council." on 2026-12-24. The council's opinion was the option "Drop them all,
  and add one sentence so the link ones stop coming back". For this finding that means `fix spec`. The finding itself is
  dropped like the others; its entry carries the one sentence that the option adds to the rule on link warnings. Rules
  to change: R-6KVKF.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add one
  sentence to the rule on link warnings: it catches common disguises only, it will sometimes miss one or warn about an
  honest link, and reports of further ones aren't wanted, because the address shown on hover is what counts. No
  characters are added to the table. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## long-wrapped-address-opens-cut-short.md

- Outcome: `fix code`
- Assessment: A program prints a very long web address, such as a signed download or sign-in link, over many lines.
  Clicking its first line opens only the first two thousand or so characters, so the page fails. Clicking near its end
  does nothing, or opens another address contained in it. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. links.rs url_window stops adding wrapped rows once 2048 units were read in either direction, and
  row_links matches the clipped text without checking whether the match touches a clipped edge. From the first row of a
  3,000-character address the match is a prefix; from a row more than about 2,048 characters in, the start is missing.
  From rows in between, both ends are reached and the whole address opens. The click compares the same clipped result
  and opens it. R-1A6GH says that a line over 8,192 units is 'not linkified', which this path does not apply; no test
  covers the 2,048 limit. Not verified: Not run. How often agents print addresses this long. Bucket: `other`. other is
  right: rare, and the failure shows.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Read the whole wrapped line up to the limit that already applies to file paths, so that long
  addresses work; or, at the least, offer no link when the address is cut at the limit. About 55 lines, tests included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## trailing-colon-blocks-file-link.md

- Outcome: `fix code`
- Assessment: A compiler or linter prints an error with the file name, line and a colon, such as "src/a.c:12:5: error".
  You hover over the file name to open or download it and nothing happens, although the same path without that last
  colon is a link. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. paths.rs:68
  `SENTENCE_END` and paths.rs:70 `CHUNK_END` have no colon, and paths.rs:63 `LOCATION` is anchored at the end, so
  `path_tokens` (143-173) keeps `src/a.c:12:5:` whole and the host finds no such file. Without a slash, `main.c:12:5:`
  matches `SCHEME` (paths.rs:60) and is refused. tests/paths.rs:161 covers a location followed by `).` but not by a
  colon; the label test (tests/paths.rs:553-554) pins `video/mp4:` with its colon. The same recognizer serves
  transcripts in the Farhelm interface. No correction to the finding. Bucket: `other`. `other` is right; a convenience
  is missing and nothing wrong opens.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Strip one colon that follows a line or line:column suffix before stripping the suffix, in both
  places that judge the token. The broader shape also strips a bare label colon ("Modified src/main.rs:") and updates
  the test that pins it. About 35 lines, tests included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## two-long-paths-joined-as-one.md

- Outcome: `fix spec+code`
- Assessment: A command lists exactly two long file paths, one per line, in a terminal of ordinary width. Farhelm takes
  the second line for the rest of the first and looks for a file with both names run together. Neither path can be
  clicked or downloaded. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. paths.rs
  `cut_path_link` (about 472-525) joins when the lower token is at least as wide as the free columns less four, and its
  exclusions are punctuation, `~/` and dividers only, not a tail that is a complete path itself. `path_links` (about
  347-380) then drops both single-row paths because the joined one overlaps them, and nothing falls back when the host
  reports the joined file missing. I checked the arithmetic for 48 and 52 columns at width 80: 28 free is less than 52,
  so they join. Three or more such rows form a chain and are left alone, as the finding says. The test
  `a_tail_that_opens_a_new_home_path_is_never_a_continuation` (tests/paths.rs:585) records the same harm ("leaving
  neither file clickable") and fixed only the `~/` spelling. Not verified: Not run. Bucket: `other`. `other` is right;
  links are missing and nothing wrong is opened or saved.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec+code`. Rules to change: R-1TGWM, R-1ZDXK.
- Completion criteria: Offer the two separate paths again when the host doesn't find the joined file, or refuse to join
  when the lower row is a path in its own right. Refusing is simpler but breaks a real break in the middle of a folder
  path, whose rest also looks like a path. About 90 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## parenthesis-cuts-printed-address.md

- Outcome: `fix code`
- Assessment: An agent or program prints a web address such as a Wikipedia link ending in 'Rust_(programming_language)'.
  Clicking it opens the address only up to the parenthesis, so you land on another page or an error. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. links.rs URLS: the class for the middle of an address
  excludes ! ' ( ) and *, so the match for https://en.wikipedia.org/wiki/Rust_(programming_language) ends at 'Rust_',
  which host_prefixed accepts because only the site is compared. row_links (terminals) and text_web_ranges (the chat
  view's transcript) share the pattern, and the click opens the matched text. Printed addresses get no hover (R-2VP7A),
  so the only hint is where the underline stops. The one existing test with a parenthesis is a closing one after a
  complete address (tests/links.rs prose_detection_and_native_browser_scheme_boundary), which must keep working. Not
  verified: Not run. Bucket: `other`. other is defensible; high is arguable, because this is ordinary use and affects
  both terminals and the chat view.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Allow these characters inside an address, and drop an unbalanced closing parenthesis or a
  trailing quote, '!' or '*' from its end. This can share one change with the bold-address finding. About 55 lines,
  tests included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## bold-markdown-address-keeps-asterisk.md

- Outcome: `fix code`
- Assessment: You view a Markdown file or a diff in a terminal and click a web address written in bold. The browser gets
  the address with an extra asterisk, which usually leads to a missing page or an unknown site. A bold localhost address
  with a port isn't clickable at all. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  links.rs URLS: the middle class excludes '*', but the class for the last character does not, so
  **https://example.test/a** matches 'https://example.test/a*'. Without a path the asterisk lands in the site name;
  after a port it makes the address invalid, so host_prefixed refuses the link. R-38NZE treats 'Markdown emphasis after
  an address' as decoration, but only when judging a hyperlink's text. I found no test of a printed address followed by
  '*'. Not verified: Not run. Bucket: `other`. other is right: the click visibly fails and nothing is lost.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Don't let an address end in an asterisk, with tests for the three examples. It is one character
  in the pattern, best done together with the parenthesis finding. About 15 lines, tests included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## mac-ctrl-option-enter-not-sent.md

- Outcome: `fix code`
- Assessment: On a Mac you press Ctrl+Option+Enter or Ctrl+Option+Tab in a terminal, for example because you bound it in
  your editor. The program does not get that key from Farhelm. The same keys work in the Linux app. Partly correct.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. The Mac backend gives Enter and Tab a character
  whatever modifiers are held (vendor/gpui_platform_macos/src/events.rs:387-394). In map_key
  (farhelm-input-mapping/src/keys.rs:175-179) the rule for Ctrl plus Alt then sees text that differs from the key's name
  and treats the key as text input. Its neighbours are limited to printable keys; this one is not. The test
  appkit_named_key_character_does_not_bypass_key_mapping (src/tests.rs:777) states the intent but tries only plain and
  Shift Enter. Linux leaves out control characters. The key then goes to the Mac's text input system
  (gpui_platform_macos/src/window.rs:3137-3146). Not verified: What macOS then does with the key: it may type a line end
  or tab after all, or nothing. Needs a Mac. Bucket: `other`. other is right: rare chords.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Limit that rule to printable keys, as its neighbours are, and extend the existing test to these
  modifiers. About 25 lines, tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## alt-symbols-wrong-on-non-us-layouts.md

- Outcome: `fix code`
- Assessment: In the Linux app with a French or German keyboard, you press Alt with a digit or symbol in a terminal. The
  program receives a different one: Alt+& arrives as Alt+7, for example. Your editor or shell then runs another
  shortcut, or none. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  farhelm-input-mapping/src/keys.rs: infer() finds the US key that prints the symbol (& is Shift+7), then map_key resets
  the implied Shift and uses the Shift really held (keys.rs, `key.mods = 0` for native events). The supervisor turns
  that key number and Shift into a character by the US layout (farhelm-supervisor/src/grid_input.rs:517, 547-573), so &
  becomes 7, and a shifted 1 on a French keyboard becomes an exclamation mark. The tests use a US layout only. Letters
  are unaffected, and on a Mac Option types characters instead. The Linux app has no installer yet (R-8QWNH). Not
  verified: Not run on such a keyboard; the layouts are from general knowledge. Bucket: `other`. other is right today;
  it could count as high once the Linux app is released, since it would be ordinary use on those keyboards.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: When Alt is held and the key prints a symbol or digit, keep the Shift that belongs to that symbol
  on the US layout, so that the pair names the typed character; leave letters and Ctrl as they are. About 45 lines,
  tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## ctrl-slash-sends-nothing.md

- Outcome: `fix code`
- Assessment: You press Ctrl+/ in a session, for example to undo in a shell or editor or to trigger a shortcut in an
  agent. Nothing reaches the program and nothing tells you why. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. crates/gui/farhelm-input-mapping/src/keys.rs client_action: the Ctrl arm accepts key codes
  65-90, 32, 51-56 and 219-221; slash (191) is missing, so it passes through.
  crates/farhelm-supervisor/src/grid_input.rs other_key has no Ctrl case for it and returns nothing. The fixture
  crates/farhelm-supervisor/tests/fixtures/grid-keys.jsonl:1184 pins empty output. No app shortcut uses the chord.
  R-CAP7W says what works over plain SSH must work here, apart from the limits in R-PT2FR, whose list is 'the whole set
  of accepted divergences'; Ctrl+/ is not on it. R-Y5AV7 accepts only Ctrl+_ on Linux. Not verified: That common
  terminals send byte 0x1f for Ctrl+/ was not tested here, nor what macOS does with the chord before Farhelm sees it.
  Bucket: `other`. The bucket fits: one chord, no lost work.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Map Ctrl+/ to byte 0x1f in both key mappings and update both key fixtures. Alternative: list the
  chord as an accepted limit in R-PT2FR. About 20 lines, tests included.
- Execution: planned in `plans/queue/keyboards-type-their-letters.md`

## wheel-notch-scrolls-history-threefold.md

- Outcome: `fix code`
- Assessment: On Linux you turn a mouse wheel one click over a session's history. The view jumps three times the
  intended distance, so it is easy to scroll past what you were reading. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/gui/farhelm-input-mapping/src/pointer.rs:208-228 multiplies each line of
  wheel movement by 50 px. vendor/gpui_platform_linux platform.rs:46 already multiplies a notch by SCROLL_LINES = 3.0
  (x11/client.rs:1316-1319 and 2546, wayland/client.rs:2738 and 2766), and terminal/attached.rs:1488-1535 passes it on
  unchanged: 150 px per notch. The tests (pointer.rs:249, attached/tests.rs:3278) feed 1.0, which Linux never sends. The
  Mac path (events.rs:282-288) has no such multiplier. Programs that handle the wheel themselves get one report per
  event and are unaffected. Not verified: Read from source only; the real scroll distance was not measured. Bucket:
  `other`. Could fit high: ordinary use for Linux wheel users, though it is an annoyance with no loss. Not highest.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Divide line-based wheel movement by the platform's three lines on Linux before applying the
  distance, and make the tests use the value the platform sends. Alternative: keep the faster speed and correct the
  comments and tests. About 25 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## review-host-double-click-advises-denying.md

- Outcome: `fix code`
- Assessment: An agent asks to add a host and you double-click Review host. The Add host dialog opens, and the card
  tells you to close the other dialog first. But that dialog belongs to this request, so closing it denies the request
  and drops what you typed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  approvals/region.rs `answer` sends every Allow press on a host-add card to `hosts::add::open_for_agent`, which first
  refuses for any open focus-taking layer without asking whose it is (hosts/add.rs, `focus_layer_open`), with the words
  "Another dialog is open. Close it first, then try opening Add host again." The dialog's Cancel, close and Escape
  answer Deny (R-DJJX6). The card stays usable above dialogs. The queued plan `questions-need-a-fresh-click.md` ignores
  a double-click's second half only for questions and tab closes, so it doesn't cover this button. Not verified: Not
  run, including whether the second click of a fast double-click arrives after the dialog has opened. Bucket: `other`.
  `other` is right; no host is added wrongly and the agent can ask again.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Do nothing when the open dialog already belongs to this request, and when it belongs to another
  agent's request say to finish that one, since closing it denies it. Ignoring only the second click would leave a
  later, separate press with the same bad advice. About 60 lines, tests included.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## disabled-checkbox-test-presses-cancel-out.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. If an update made greyed-out settings clickable again, the test meant to catch
  that could pass, because it switches the setting twice and checks only at the end. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. components/tests/checkbox.rs, end of
  `a_checkbox_toggles_on_a_click_or_space_and_not_on_enter`: after `disabled.set(true)` it clicks, presses Space, and
  asserts once that the box is still on. If the unavailable state were ignored entirely, the click would turn it off and
  Space on again. The earlier steps of the same test show both presses toggling in turn. As the finding says, a break in
  only one of the two paths is still caught. Not verified: The mutation was not run, and neither was a search for a
  screen's test that would catch the same loss. Bucket: `other`. `other` is right; no effect on users.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert once after the click and again after Space. About 6 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## suspended-card-golden-readiness-check-inert.md

- Outcome: `fix code`
- Assessment: No user sees this. The reference picture of a suspended session is meant to wait until a button is
  disabled, but the wait does nothing, so a picture taken too early could be accepted or fail at random. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/goldens/session_pane.rs
  around :290-325 reads the node's `disabled` value, which vendor/gpui window.rs (around :4922) takes from the
  accessibility flag. A search of vendor/gpui/src and crates/gui finds nothing that sets that flag (no `set_disabled`).
  Not verified: Whether a too-early frame is ever captured in practice. Bucket: `other`.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Check whether the button accepts clicks instead of the flag nothing sets. About 8 lines, tests
  included.
- Execution: planned in `plans/queue/tests-gui-sessions.md`

## settings-token-clear-warning-silent.md

- Outcome: `fix code`
- Assessment: You use a screen reader and change the notification server in Settings. The screen warns that saving
  clears the saved access token, but your screen reader never says so. The same goes for why a credential can't be
  deleted. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/ntfy.rs:1293 and
  settings/credentials/editor.rs:543 use choices::help (choices.rs:706), a plain block with no role. card::help
  (card.rs:113) has a label role and value. The token field's own help also changes to say the saved token is cleared
  (ntfy.rs:105, :1284), but a text field's help reaches assistive technology only as a tooltip
  (components/text_input.rs:1032, describe=false at about :1445), so it doesn't stand in. Not verified: No screen reader
  was run, and whether one reads the tooltip on focus was not checked. Bucket: `other`. other is right: the token can be
  entered again. What settles it: R-R6TZG: 'All consent, warning and status text shown in the desktop app is exposed to
  assistive technology'. The gap R-R42A3 records covers approval text only.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Draw both lines with the help helper that has a role and a value, with a test. About 30 lines,
  tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## launcher-failure-text-not-keyboard-scrollable.md

- Outcome: `fix code`
- Assessment: A launch fails with a long error, which appears in a small scrolling area of the launcher. With only the
  keyboard you cannot move into that area, so the rest of the message is out of reach. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. components/dialog.rs about :640-656 limits the notices area to 24%
  of the height (:71) and gives it a keyboard stop only when asked. launcher/view.rs asks for one only while the inline
  sandbox question shows; the refusal is plain text. The Trash dialog asks for it (trash/dialog.rs:738). R-A06TZ: "A
  scrollable region whose content holds nothing focusable gets its own tab stop with an accessible name." R-R42A3 lists
  only the bell list as a gap, and R-4QMTF does not accept this one. Not verified: That real errors are long enough to
  overflow; nothing was rendered. Bucket: `other`. `other` is right: only long errors for keyboard-only users.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Ask for the notices stop whenever the launcher shows a failure, or have every dialog add it when
  its notices overflow. The queued plan questions-need-a-fresh-click (its PR 6) reworks the nearby question check, so do
  this after it. About 60 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## unavailable-menu-item-shows-no-focus.md

- Outcome: `fix code`
- Assessment: You move through a session's or host's menu with the arrow keys. When you reach a greyed-out command, the
  highlight disappears and you can't see where you are until you press an arrow again. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. components/menu_item.rs:
  `focused = enabled && focus.is_focused(window)`, and both the fill (`lit`) and the ring derive from it, so an
  unavailable item that holds focus draws neither. The module docs keep it reachable on purpose and state "no fill", but
  say nothing about the ring. The arrow keys do stop on it. Its tooltip still appears after a moment. Not verified:
  Whether the missing ring was intended as part of the no-fill look. Bucket: `other`. `other` is right: a moment's
  confusion, and pressing Enter there does nothing.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Draw the keyboard ring on a focused unavailable item too, in a color visible without the fill,
  and keep it unfilled. About 35 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## unavailable-controls-read-as-available.md

- Outcome: `fix spec+code`
- Assessment: You use Farhelm with a screen reader. A greyed-out button, checkbox or menu command is read like any
  other, so you press Rename while the session is busy and nothing happens, with no hint why. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. No code in the GUI crate or vendored GPUI's elements sets the
  accessibility state for "disabled" (search for aria_disabled and set_disabled finds nothing); components/menu_item.rs
  and components/button.rs change only opacity and handlers. session_list/menu.rs keeps Rename's ordinary description
  while busy. Corrected: the finding says that the test driver's record would need a new field. It already has one
  (vendor/gpui/src/window.rs:4922 reads `node.is_disabled()`), so tests can check this once something sets it. Not
  verified: What a screen reader actually says; none was run. Bucket: `other`. `other` is right; pressing such a control
  does nothing.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix spec+code`. Rules to change: R-R6TZG.
- Completion criteria: Set the disabled state in the shared button, menu item, checkbox, select and option components,
  either through one helper on the existing accessibility hook or with a small builder added to vendored GPUI. A rule
  should state it. About 120 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## menu-help-never-reaches-screen-readers.md

- Outcome: `fix code`
- Assessment: With a screen reader you open a host's menu. Adopt says which host ID it accepts, but not that it also
  resets the host's permissions and clears its saved credentials and tunnels, and it acts at once. Suspend is read
  without the reason it is unavailable. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  components/menu_item.rs passes the hover help as a tooltip only ("The visible description is the accessible
  description, so the help is the tooltip alone") and describes the item only by its description or suffix.
  hosts/menu.rs: Suspend and Resume have help and no description; Adopt's description is "Accept identity ..." while the
  consequences are only in its help. hosts/remedies.rs `adopt` sends at once. The same warning is in the host's mismatch
  line (hosts/identity/phase.rs, IdentityMismatch), outside the menu. Note that a sighted user gets Adopt's warning only
  by hovering, too. Not verified: Whether that line is always present, and read, while Adopt is offered. Bucket:
  `other`. `other` fits if clearing a host's saved credential choices is not counted as losing credentials; the same
  warning is shown on the host's row. If it does count, this is `highest`.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: In the shared menu item, use the help as the spoken description when there is none and add it
  when it says something else. Or give these three items visible descriptions with the reason and the consequence, which
  would help everyone. About 50 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## launcher-tab-strip-rule-stale.md

- Outcome: `fix spec`
- Assessment: The internal description says that the launcher's tabs are a special case drawn apart from the shared
  ones. They now use the shared ones, so someone changing tabs could wrongly believe the launcher is unaffected.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-XBXJ6 (components/CONTRACT.md:427-430)
  says the launcher draws its own strip. launcher/view.rs about :3042 uses `TabStrip::new("launcher-tabs", ...)`, and
  the only non-test caller of `on_enter_choice` is components/tab_strip.rs:298. The same stale statement is in
  components/mod.rs:550-551 and components/tests/enter_choice.rs:18-20. components/tests/tab_strip.rs:65 covers the
  shipped strip. Bucket: `other`. `other` is right: no user effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-XBXJ6.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Correct the
  rule and the two stale comments. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## reconnect-card-details-silent.md

- Outcome: `fix code`
- Assessment: You use a screen reader and a session loses its connection. You hear the card's heading, but not the
  explanation or how the retry is going; "Loading sessions" and similar status lines are missing too. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/terminal/chrome.rs:252-325: the
  cover has a status role and a label holding only the heading; the explanation and progress line are bare strings,
  which GPUI leaves out of the accessibility tree (vendor/gpui/src/elements/text.rs ~183). The same holds for
  session_pane.rs ~1233-1238 ("Loading sessions…") and status_line in session_list.rs:1526. Not among the gaps R-R42A3
  accepts. Likelihood is over all users; for a screen reader user it is ordinary. Not verified: Not checked with a real
  screen reader. Bucket: `other`. Other fits; same handling as earlier findings of this kind. What settles it: R-R6TZG:
  "All consent, warning and status text shown in the desktop app is exposed to assistive technology (screen readers and
  similar)."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Give those lines a text role and name so they can be read, without announcing every retry. About
  70 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## quick-launch-pill-silent-to-screen-readers.md

- Outcome: `fix code`
- Assessment: You start a quick-launch key sequence while using a screen reader. Farhelm now takes every key you type
  and shows what is queued and which keys launch or cancel, but your screen reader finds only an unnamed, empty status.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. components/sequence_pill.rs `render`
  ends in a node with the Status role and no name, value or description. Its label, chips, word and hint are bare text
  without accessible nodes. templates/armed.rs `PillView::render` returns that pill as it is and adds nothing. Warnings
  about unbound number keys are among the chips. Not verified: Not run with a screen reader. Bucket: `other`. `other` is
  right: Escape still cancels, and only what was typed is launched. What settles it: R-R6TZG
  (CONTRACT/keyboard-focus.md): "All consent, warning and status text shown in the desktop app is exposed to assistive
  technology". R-CST41 calls this "A non-modal amber status pill". R-R42A3's list of known gaps names only approval
  text.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Give the pill one accessible name made of its label, queued entries, the word being typed,
  candidates and hint, with names spelled as shown, and check it in the sequence tests. About 60 lines, tests included.
  Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue
  removal or the changelog fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## focus-help-stays-after-empty-space-press.md

- Outcome: `fix code`
- Assessment: You move to a control with the keyboard and its help card appears. You then click an empty part of the
  window, and the card stays there although you have switched to the mouse. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. pointer_pressed (layers/tooltip.rs:622) runs only from controls that have help. The
  window-wide press listener (focus.rs, about 1040-1052) records the input and click but does not put help away; the
  only callers that do are layers.rs:1406, layers.rs:1827 and tooltip.rs:634. The module's note of known deviations does
  not list this. Rules read in full: R-MJM9P, R-QA2VK. Paths under crates/gui/farhelm-gui/src/. Not verified: Confirmed
  from source, not by running the app. Bucket: `other`. `other` is right: a lingering card, nothing lost. What settles
  it: R-MJM9P: "Escape with no layer open, or a press, puts focus help away until focus next lands on a control".
  R-QA2VK: "The focus ring, and the hover help that focus shows, show while the user's latest press in the window was a
  key rather than a mouse button".
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Put focus help away from the window-wide press listener, with a test that presses empty space.
  About 50 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## block-selection-with-empty-top-row-ignored.md

- Outcome: `fix code`
- Assessment: You Alt-drag a rectangle of text in a message box, and its top line happens to be empty there. Pressing
  Ctrl+C in an agent's chat then clears your whole draft instead of copying, though Up brings it back. On a Mac, Cmd+X
  in New session starts a quick-launch sequence instead of cutting. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. components/text_input.rs:707 `selection_empty` asks only the library's active selection
  (`selected_range()`), while the library's Copy and Cut look at all of them (gpui-base 1.1.0 state.rs:984
  `is_copyable`). A rectangular drag makes one selection per row, top row first. All four interceptors (lines about
  1507-1567) use `selection_empty`. The library publicly offers `selections()` (state.rs:4393), so the fix is available.
  The line numbers in the finding have moved. Not verified: Not run. I confirmed in the library's source that the top
  row's selection is the active one. Bucket: `other`. `other` is right: the draft can be recalled. What settles it:
  R-NJ651: "In the launcher's own text fields the prefix starts a sequence only when no text is selected; with a
  selection it keeps that normal Cut or text-direction key." R-DBDAA for the chat's message box: "ordinary copying, menu
  handling and typing are unchanged."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Treat the selection as empty only when every selection is empty, and add a multi-line case to the
  tests of both keys. About 40 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and
  docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the
  item back to the maintainer.
- Execution: planned in `plans/queue/direct-composer-keys.md`

## recipe-tunnel-access-warning-silent.md

- Outcome: `fix code`
- Assessment: You use a screen reader and add a tunnel to a recipe. The screen explains who will be able to connect
  through it, but the screen reader isn't given that text. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. settings/recipes/editor.rs:1300-1304 uses the plain help helper, which has no role. The host settings'
  tunnel page (hosts/settings/tunnels.rs, about :399) gives the same kind of text a note role and a name. Not verified:
  No screen reader was run. Bucket: `other`. other is right, not highest: saving the recipe opens nothing by itself, and
  the text is on screen.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Give the line the note role and its words as a name, as the host's tunnel page does, with a test.
  About 20 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## ctrl-insert-interrupts-direct-agent.md

- Outcome: `fix code`
- Assessment: On Linux you press Ctrl+Insert, an older shortcut for Copy, in an agent's chat with nothing selected in
  the message box. Instead of doing nothing it clears your draft, or stops the agent's work if the box is empty.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. components/text_input.rs,
  `on_interrupt`'s Linux arm captures the library's Copy action, not a key, and runs the owner's handler when nothing is
  selected. gpui-base 1.1.0 state.rs:308 and :319 bind both Ctrl+C and Ctrl+Insert to it on Linux. The Mac arm matches
  the Ctrl+C key itself, so it isn't affected. The draft comes back with Up; a stopped turn doesn't. Not verified: Not
  run. Bucket: `other`. `other` is right; a stopped turn can be asked again.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Act only when the key pressed was Ctrl+C, as on the Mac, or bind Ctrl+Insert in text fields to an
  action that only copies. The Edit menu's Copy goes through the same Copy action and would be worth checking with it.
  About 35 lines, tests included.
- Execution: planned in `plans/queue/direct-composer-keys.md`

## permission-warning-ending-moves-focus.md

- Outcome: `fix code`
- Assessment: You are using the keyboard on the permission options while the temporary red warning shows. When it goes
  away by itself or you undo it, keyboard focus jumps to another control, so your next key press acts somewhere else.
  Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/view/escalation.rs:291-314
  adds and removes an animated wrapper with its own id (vendor/gpui/src/elements/animation.rs:411). A control's focus
  handle is stored by element identity (focus.rs:2106-2114), so the permission option gets a new handle when the wrapper
  changes and the old one loses focus. Recovery then picks the closest remaining control (focus.rs:1334), or the search
  field when a template is applied (view.rs:1189). Corrected: which control the timer route lands on is not established.
  Not verified: Not observed running; which control receives focus depends on the drawn layout. Bucket: `other`. `other`
  fits: any changed option is visible before launch.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Keep one constant element identity around the permission options, drawing the outline inside it,
  and test that focus survives the warning's start and end. About 40 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## catch-up-shape-breaches-untested.md

- Outcome: `fix code`
- Assessment: When you open a session, Farhelm checks that the history arrives in the expected order and shows an error
  if it does not. Two of those checks could be broken by a later change without anyone noticing. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/direct_agent/view.rs:3114
  (`snapshot != self.awaiting_snapshot`, so a second snapshot) and view.rs:3604 (end marker while still awaiting the
  snapshot). tests.rs:5512 covers only an event before the snapshot, and no test expects these errors. Correction: a
  quiet catch-up ended by the idle bound is not a fault under R-48NJ4. Not verified: No mutation was run. Bucket:
  `other`. other is right: the shipped code is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Two short tests modeled on the existing one: a second snapshot, and an end marker before any
  snapshot. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## late-paste-test-leaves-read-unanswered.md

- Outcome: `fix code`
- Assessment: If you paste and then move to another field before the clipboard answers, the paste must not land in the
  wrong place. The test for this ends one step early, so a mistake that leaves a clipboard read pending could go
  unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/direct_agent/tests.rs:13298: the last step answers one clipboard read, asserts the text and
  remounts without asserting that no read is left. The guarded code is `paste_via_kit` at components/text_input.rs:507
  (focus check and blur revision, 529). Not verified: No mutation was run. Bucket: `other`. other is right: the shipped
  code is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert that no clipboard read is outstanding before the remount. About 5 lines, tests included.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## enter-on-closing-choice-menu-sends-command.md

- Outcome: `fix code`
- Assessment: The command menu can stay visible for one more frame after Farhelm has decided to close it. Enter in that
  instant sends the typed command to the agent as a message, not the choice you still see selected. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. Render defers closing the menu (about
  crates/gui/farhelm-gui/src/direct_agent/view.rs:9890), so one frame shows it while its state is already closed, and
  Enter then takes the typed text. It also needs an agent command named like a model choice, completed with Tab, then
  withdrawn and offered again at that moment. Not verified: Follows from source; not run. Bucket: `other`.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Refuse Enter while the shown frame still has a menu that is closing; best done with
  trailing-enter-sends-fragment-when-default-withdrawn.md. About 40 lines, tests included.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## enter-follows-unshown-menu-visibility.md

- Outcome: `fix spec+code`
- Assessment: In a very short window the command menu is hidden for lack of room. If room returns just as you press
  Enter, Farhelm may run the selected command before you see the menu. If that command starts a fresh conversation,
  messages still waiting are discarded. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. slash_shown_open (crates/gui/farhelm-gui/src/direct_agent/view.rs:5101) judges room by the last drawn
  frame, not the last shown one, and in_view in slash.rs does not notice a hidden frame in between. Clicks are guarded
  by placement, Enter is not. Corrected: the route needs a window smaller than Farhelm's 720x560 minimum
  (crates/gui/farhelm-gui/src/bootstrap.rs:199), which R-A373P says cannot happen. On Linux that minimum is only passed
  on to the window manager (vendor/gpui_platform_linux/src/linux/wayland/window.rs:289, x11/window.rs:793). Not
  verified: Whether a real tiling window manager makes the window smaller than its minimum, and the key timing; both
  need running it. Bucket: `other`. Would be highest if a window manager is shown to shrink the window below the
  minimum, since waiting messages could then be discarded unseen. No such route is established.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix spec+code`.
  Rules to change: R-51AQN.
- Completion criteria: Let Enter require the same shown placement a click already requires; one test. Fits beside
  trailing-enter-sends-fragment-when-default-withdrawn.md. About 40 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## recording-clock-test-misses-second-clock.md

- Outcome: `fix code`
- Assessment: While you record a voice message, the session view and the recording display should share one timer. If a
  later change made each run its own, the seconds could drift apart and the test meant to catch it would still pass.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/direct_agent/tests.rs:30948 asserts only this view's `clock_handles() == (1, 0)`.
  ticker.rs:664 `clock_holders` counts one view's holders, while voice/overlay.rs:123-125 takes its own clock in
  separate keyed state when none is lent (lending is at view.rs about 9987). Not verified: No mutation was run. Bucket:
  `other`. other is right: the shipped code is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Also assert that the total number of one-second clock holders across all views is one, with a
  small test-only count. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## narrow-heading-test-skips-unfinished-count.md

- Outcome: `fix code`
- Assessment: When the window is narrow, the heading over an agent's work drops parts in a set order. The test ignores
  the part that counts unfinished steps, so that part could disappear too early or overlap without the test failing.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/direct_agent/tests/work.rs:854: the third case (881) expects the same states as the second,
  and text starting with a middle dot is skipped (933). The part is drawn by view.rs `work_title` (6881) with a
  `-trail-` selector (about 6953) that no test uses. Not verified: No mutation was run. Bucket: `other`. other is right:
  the shipped code is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Record in the existing loop whether the trailing count is visible and assert where it goes. About
  15 lines, tests included.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## table-pan-wiring-untested.md

- Outcome: `fix code`
- Assessment: Holding Shift while scrolling moves a wide table sideways, and each new swipe decides afresh what it
  moves. If a later change disconnected either one, no test would notice. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:61 `swipe` always sends no
  modifiers and the default phase, and no direct_agent test sends a wheel event with Shift or a touch phase. The
  untested wiring is view.rs `table_wheel` (about 7968-7990: shift and `touch_phase == Started`) and
  `pans.pointer_moved()` at view.rs:9641. The gesture logic itself has unit tests. Not verified: No mutation was run.
  Bucket: `other`. other is right: the shipped code is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Two view-level tests through a swipe helper that takes modifiers and phase: Shift with a vertical
  wheel, and a new gesture or pointer move that ends the previous claim. About 45 lines, tests included.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## key-press-helper-self-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: Nothing is wrong for users today. Many keyboard tests of the desktop app rely on a shared step that
  checks, after a key press, that menus and focus are still sound. If that check were lost, no test would notice, and
  keyboard bugs that leave a stray menu could then slip through. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. test_support.rs:344-348: keys() first calls show_next_frame, which settles and checks, then
  sends the keys, then checks. keys_checks (about 1722) breaks the window beforehand, so the first check already panics
  with the expected words. click_checks lets the click itself cause the break, which is the right shape; the scene
  already has a button that would do it. Not verified: Not executed. Bucket: `other`. other is right: a test defect
  without a product fault.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: In that test, focus the scene's button and let Enter open the bad menu, so that only the check
  after the keys can catch it. About 12 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## experimental-badge-highlight-not-pictured.md

- Outcome: `fix code`
- Assessment: The Experimental badge changes color on a highlighted row so it stays readable. No reference picture is
  made to show that, so the badge could become unreadable there without anyone noticing. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/goldens/launcher.rs:903-916 describes
  and sets up the scenes, and `show_experimental` (:2223-2268) waits only for the badge to be visible, never for its row
  to be highlighted. The badge is drawn at launcher search.rs:1380, 1405, 1531 and start.rs:547, 735. R-X7A0R requires
  the inverse contrast; R-ZXHK1 leaves golden coverage to review. The captures in tests/goldens.txt:389-392 have changed
  since the finding was written. Not verified: I did not look at the pictures themselves. Bucket: `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Highlight the badged row in the narrow scene and the recent setup in the wide one, require the
  highlight before capture, and re-capture. About 25 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## flags-block-and-divider-ring-not-pictured.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. The box warning that custom permission flags count as YOLO, or the outline showing
  that the sidebar divider has keyboard focus, could become unreadable in an update without any check noticing.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. A search of
  crates/gui/farhelm-gui/src/goldens for the flags block, divider and grip finds only the Bash template fixture
  (goldens/templates.rs:200), and a shell draws no such block. The only shipped users of the block are
  launcher/view/choices.rs:684 and templates/editor/rows.rs:651. Both are components (components/mod.rs exports
  `CustomFlags`, `Divider` and `DividerGrip`). The goldens added since the reviewed commit don't draw them either. Not
  verified: I searched the scenes' source and did not look at the stored pictures. Bucket: `other`. `other` is right; no
  wrong drawing was found. What settles it: R-ZXHK1 (components/CONTRACT.md): "Each component and each dialog frame has
  a golden screenshot"; "whether every component and frame has a case is held by review."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Add two scenes: the flags block with parsed words and with an error, and the divider focused by
  keyboard. About 70 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not
  counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back
  to the maintainer.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## host-retry-can-send-deletion.md

- Outcome: `fix code`
- Assessment: You press Retry to reconnect to a sandbox. If its deletion fails at that very moment, the press repeats
  the deletion instead. You had already confirmed that deletion, so nothing else is lost. Partly correct. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. The mechanism is confirmed:
  crates/gui/farhelm-gui/src/hosts/remedies.rs:179-192 chooses what Retry does from the live state, while the menu drew
  its words from the shown state. The harm is limited: the helm repeats a deletion only for a machine whose confirmed
  deletion failed. R-DT3YT favors acting on what was drawn, and the sibling commands Re-run and Remove were changed to
  do so. Not verified: Not run. Bucket: `other`. Mentions deletion, but not highest: no machine beyond an already
  confirmed deletion is reached.
- Decision: One question settled 25 findings: "Can these very rare cases stay as they are, although the result would
  matter?" The maintainer chose "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" on
  2026-12-24: Fixes the cases where Farhelm acts on a machine or service it didn't check, weakens an approval, leaves an
  agent running unseen, or loses your words or a control you need. Leaves lost notices after a double failure, very
  narrow moments, and what you accepted before. Retry on a failed sandbox deletion is among the 13; you called it
  harmless twice in November. For this finding that means `fix code`.
- Completion criteria: Let Retry carry what it meant when drawn, and do nothing if that no longer applies, as Re-run
  does. About 45 lines, tests included.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## host-phase-words-test-omits-sign-in.md

- Outcome: `fix code`
- Assessment: A test checks the status words and color shown for each host state, but leaves out the sign-in states and
  a machine managed by another Farhelm. A wrong word or color there could slip through. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs:42-164 has
  no case for owned-elsewhere, sign-in-needed or waiting-for-sign-in; phase.rs:49-52 words the last two.
  hosts/tests.rs:1541-1685 uses the sign-in states, but I did not check that it asserts their words or tone. Not
  verified: Not run. Bucket: `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the three missing states to the test's table. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## sandbox-identity-advice-names-ssh-settings.md

- Outcome: `fix code`
- Assessment: If a sandbox comes back looking like a different machine, Farhelm advises fixing its address and warns
  about settings that only ordinary SSH machines have. The user looks for settings that are not there. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/hosts/identity/phase.rs:690 (`remedy`) words the advice by state alone, and the Adopt help
  in hosts/menu.rs is the same for every kind of host. hosts/offers.rs:187-226 gives a destination, credentials and
  tunnels only to SSH hosts. The `fixed_in_settings` doc comment itself says a sandbox can show the same remedy although
  its address is Farhelm's to manage. R-NQMYN limits those resets to ordinary SSH hosts; permissions are reset for all.
  Not verified: I did not trace how a sandbox reaches this state (its data directory wiped inside the sandbox); that
  route is the reviewer's. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Word the advice and the Adopt help by kind of host, keeping the two in step. About 60 lines,
  tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## duplicate-host-advice-removes-local-host.md

- Outcome: `fix spec+code`
- Assessment: If you add an address that turns out to be the computer Farhelm runs on, the message tells you to remove
  the other entry. That entry is this computer, which has no Remove. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. crates/gui/farhelm-gui/src/hosts/identity/phase.rs around :712-720 gives the same advice for
  every twin; the twin comes from hosts.rs around :568-573; hosts/offers.rs around :97-104 offers no Remove for this
  machine. The advice follows R-JWFRY's words: "asks the user to remove that entry or change this one's destination and
  then press Retry". The other half, changing the destination, does work. The helm already treats this case apart for
  uninstall (farhelm-helm/src/provisioning.rs around :9142). Not verified: Not run. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-JWFRY.
- Completion criteria: When the other entry is this computer, advise removing this entry or changing its destination,
  and say so in the rule. About 25 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## host-menu-items-move-under-click.md

- Outcome: `fix spec+code`
- Assessment: While a machine's menu is open, items can appear or vanish as background work starts or ends. The items
  below shift, so a click can land on a different command than the one you aimed at. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/menu.rs re-reads the current
  commands on every draw, and hosts/offers.rs around :590-650 drops and restores Update and Re-run as runs start and
  end. Re-run and Remove check that they act on what was shown; Update does not. The queued plan
  menus-act-on-what-you-chose.md covers only the sidebar's session and group menus. Not verified: Not run; no
  misdirected click was observed. Bucket: `other`. Arguably high: a click can land on another command, though removal
  still asks for confirmation.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix spec+code`.
  Rules to change: R-2805S.
- Completion criteria: Close the host menu when its items change, as the queued plan will do for session menus, and
  widen the rule's exception to it. Alternative: freeze the items while the menu is open. About 70 lines, tests
  included. The rule states the behavior.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## slow-machine-deletion-reported-as-refused.md

- Outcome: `fix code`
- Assessment: You confirm deleting a sandbox and it takes longer than 20 seconds. Farhelm says it couldn't remove the
  host, but the deletion is still running and will probably finish. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. crates/farhelm-helm/src/hosts.rs:1536-1590 answers after 20 s with a 504, "the removal
  carries on". crates/gui/farhelm-gui/src/hosts/remove.rs:435-440 puts "Couldn't remove this host: " before every
  refusal, this one included. Elsewhere the app treats the same answer as routine (hosts/lifecycle.rs:286-294,
  session_list/environment_delete.rs:43). Tests in hosts/environment_tests.rs around :330 and :430 pin today's wording.
  R-9DAVH and R-19PR4 accept the time limit, not a failure message; see also R-KJ5VF. Not verified: Not run. How often a
  real deletion takes more than 20 seconds is unknown. Bucket: `other`. Arguably high: it reports an irreversible
  deletion as failed while it carries on.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: On this answer, close the question and let the host's row show the deletion's progress; do the
  same for Retry on a failed deletion. Alternative: keep the question open but say that the deletion is still running.
  About 60 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## host-switch-refusal-after-settings-close.md

- Outcome: `fix spec+code`
- Assessment: You flip a switch in a machine's settings and close the dialog right away. If Farhelm then refuses the
  change, nothing tells you, and you go on believing the setting is changed. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/settings.rs:1172-1191 (`close_state`) leaves out
  the switches, Tailscale and the icon, so closing does not wait for them. The stored failure is read only at
  hosts.rs:606, for the settings dialog. A refusal can happen: crates/farhelm-helm/src/hosts.rs around :1268-1290 makes
  a Tailscale change wait and then refuses it as busy. R-VJ0D4 says switches do not hold the dialog open, with no
  mention of unseen refusals; R-0GZCQ requires errors to be shown; R-NR1D5 makes the main Settings dialog wait for its
  switches. Not verified: Not run. I found no ordinary way for turning a permission off to be refused, but did not rule
  every one out. Bucket: `other`. Would look like highest if turning off a permission could ordinarily be refused
  unseen; I found no such route.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix spec+code`. In their feedback on the council's
  opinion, which doesn't change the scope, they added: "The only reason not to fix any such things would be a
  rarity/consequence versus extreme complexity tradeoff." Rules to change: R-VJ0D4.
- Completion criteria: Either keep the dialog open until switches are saved, as the main Settings does, or show a notice
  when a change is refused after closing. About 60 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## commands-permission-help-untested.md

- Outcome: `fix code`
- Assessment: The host permission that lets agents run Farhelm commands without asking has explanations for its on and
  off states. If a change swapped them, someone could be told that agents must ask when they need not, and no test would
  notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hosts/settings/tests.rs about
  :1532 `each_permissions_help_follows_its_switch` asserts only the YOLO and own-sessions words.
  hosts/settings.rs:650-665 has three texts for the commands permission; a grep for their words across crates and
  scripts finds no assertion. The state with own-sessions on and commands off is never pushed in that test. Bucket:
  `other`. `other` is right: the shipped texts are correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Extend the existing test to assert all three texts, pushing the missing state. About 20 lines,
  tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## always-update-rule-describes-missing-save.md

- Outcome: `fix spec`
- Assessment: The product description says that turning on automatic host updates shows the change at once and undoes it
  if saving fails. The app instead waits for the save to succeed and reports a failure. Someone relying on the
  description would build or test the wrong thing. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. R-4NQ49 (CONTRACT/hosts-ui.md about :785) says the choice "turns that preference on using Settings'
  optimistic save, newest-choice rollback and corrective read". hosts/status.rs `save_auto_update` (about :549-580)
  sends one save and records a failure, and `auto_updates_on` reads only the stored value. R-898GY allows optimistic
  values only for the sidebar width and terminal text size, so the two rules conflict and the code follows R-898GY.
  Bucket: `other`. `other` is right: no user effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-4NQ49.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Reword
  R-4NQ49 to say that the preference is saved once and shown when stored, with a failure reported. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## confirmed-uninstall-dropped-by-quick-launch.md

- Outcome: `fix code`
- Assessment: You confirm uninstalling Farhelm from a host while a quick launch there is still being prepared. The
  question closes as though it worked, but nothing is uninstalled, and the reason appears only in the Hosts panel, which
  may be closed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hosts/uninstall.rs
  `submit` calls `refuse_during_launch` (:156), which writes only the Hosts panel line through `setup::not_started`,
  after `prompt::ask` has closed the question. The check before the question does not count "A quick launch still being
  prepared" (launch.rs:302 `environment_create_running`; hosts.rs:1316 `launch_in_flight`). Remove uses
  `prompt::ask_fallible` (hosts/remove.rs:321), so its question can show a failure. uninstall/tests.rs:719
  `a_launch_in_flight_refuses_uninstall_before_sending` checks only that nothing is sent. R-0762X covers the refusal,
  not where it is told. Not verified: The helm-side ordering that lets the launch start under the open question is taken
  from the finding. Nothing was run. Bucket: `other`. `other` is right: the timing is very rare and nothing is
  destroyed.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Either ask with the fallible question that Remove uses, so the refusal appears in it, or open a
  refusal dialog when the late check fails. About 60 lines, tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## add-host-hides-take-over-remedy.md

- Outcome: `fix code`
- Assessment: You add a machine that another Farhelm manages, and click elsewhere while it is being checked. The dialog
  then says only that another Farhelm manages the machine, not that pressing Add again would let you take it over.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/add.rs
  around :1258-1261: when the user has moved on, the take-over reply is shown through `ownership_problem` (:593-598),
  "Another Farhelm (...) manages this host." The setup path in the same case uses `setup::MOVED_ON`, which does give a
  next step. R-V4P1S rightly withholds the question; R-0GZCQ asks for an actionable error. Not verified: Not run.
  Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Add a sentence such as "Press Add again to take it over." in this case, with a test. About 35
  lines, tests included.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## unread-host-list-claims-zero-hosts.md

- Outcome: `fix code`
- Assessment: If the list of hosts cannot be read at startup, the Hosts panel's heading counts zero hosts. The error
  below it is right, but the heading suggests your machines are gone. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts.rs around :546-566 sets the count before looking at
  whether the list is available; the error is drawn below it. R-7M61P says a failed first read invents no hosts, and
  does not mention the count. Not verified: Not run. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Show no count while the list is unavailable and nothing was ever read, and assert that in the
  existing test. About 10 lines, tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## cancelled-add-host-install-untested.md

- Outcome: `fix code`
- Assessment: With "install without asking" on, closing the dialog while the machine is still being checked must install
  nothing there. No test covers that, so a future change could install software after the user had cancelled. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/add.rs around
  :1311-1318 submits the plan with no check of its own that the dialog is still open. The closing test in
  add/tests.rs:868 runs with asking on and never asserts that no command was sent; the without-asking tests in
  setup/tests.rs keep the dialog open. The rule is R-KTTYS. I did not establish that the shipped code installs after a
  cancel. Not verified: Not run. Bucket: `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test of the same shape as the one for cancelled-sandbox-creation-untested.md: close during
  the check, let the reply arrive, assert that nothing is sent. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## closed-add-host-probe-test-reads-early.md

- Outcome: `fix code`
- Assessment: A test should show that a machine check carries on properly after Add host is closed. It looks before the
  dialog closes, so it would not notice if closing broke the check. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. crates/gui/farhelm-gui/src/hosts/add/tests.rs:830-862 reads `in_flight` before the close, so
  the assertion says nothing about the state afterwards. Not verified: Not run. Bucket: `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Take the request's key before closing, and read the store after closing. About 8 lines, tests
  included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## cancelled-sandbox-creation-untested.md

- Outcome: `fix code`
- Assessment: With "create without asking" on, closing the dialog while the sandbox is still being checked must create
  nothing. No test covers that, so a future change could create a paid sandbox the user had cancelled. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs: the without-asking tests (around :1269, 1433, 1457, 1470)
  all keep the dialog open, and `cancel_and_escape_on_the_question_create_nothing` (:1524) has asking on. The path that
  would submit is add/tensorlake.rs:479-483. The rule is R-HRGRZ. I found no fault in the shipped code. Not verified:
  Not run. Bucket: `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test: Continue, close with Escape or Cancel, let the plan arrive, and assert that nothing
  is sent. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## setup-question-outlives-removed-host.md

- Outcome: `fix code`
- Assessment: You have the question to set up an existing host again open when that host is removed elsewhere, such as
  from another window or by an agent. The question stays, and pressing Set up closes it with nothing done and no
  message. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hosts/setup.rs: `confirm`
  (about :341) and `confirm_creation` (about :421) pass `None` as the question's subject, while hosts/uninstall.rs
  `confirm` passes `Subject::when` with `hosts::settings::gone` (hosts/settings.rs:296). `submit_plan` (about :571-585)
  puts a registered host's refusal under its row, which no longer exists. Not verified: That the helm refuses the setup,
  so nothing is installed or billed, is taken from the finding; I did not re-read the helm side. Bucket: `other`.
  `other` is right: nothing happens to any machine. What settles it: R-2805S (CONTRACT/keyboard-focus.md): "Each dialog,
  menu, popup list or confirmation goes away when the user closes it, when whatever opened it closes it, or when the
  thing it is about is gone". The fix is the subject the sibling host questions already pass.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Pass the existing host-gone subject for registered targets in both setup questions, with a test.
  About 45 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- Execution: planned in `plans/queue/host-setup-questions-hold.md`

## step-explanation-rules-contradict.md

- Outcome: `fix spec`
- Assessment: One rule says every setup step's explanation appears on the progress card; two others say only the
  snapshot step's does. A reader could "fix" the working app to match the wrong rule and remove helpful explanations.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-CM77P requires every step "with its
  status and explanation" on the card; R-EZSBF and R-38S1R say only the snapshot step's explanation enters live
  progress. The code follows R-CM77P: crates/farhelm-helm/src/provisioning/http.rs around :159-175 sends every
  explanation, and crates/gui/farhelm-gui/src/hosts/progress.rs around :640-690 shows all on the card and filters them
  in the Hosts row. Tests pin both (progress/card/tests.rs around :193, hosts/tests.rs around :982). Bucket: `other`.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-EZSBF, R-38S1R.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Reword
  R-EZSBF and R-38S1R so that they limit only the Hosts row's list. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## progress-rule-cites-removed-check.md

- Outcome: `fix spec`
- Assessment: A rule about setup progress ends with a clause about a layout check that was removed. A reader would look
  for something that is not there. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/hosts/INTERNALS.md:15-17 (R-EZSBF's summary) ends "its displayed geometry counts in
  movement equality". Apart from queue files, the phrase occurs only in the frozen old spec. The comment in
  hosts/menu/tests.rs around :666-680 says the old behavior of closing on movement was reversed. Bucket: `other`.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-EZSBF.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Delete the
  clause, together with step-explanation-rules-contradict.md, which edits the same rule. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## guarded-answer-launches-in-unseen-checkout-folder.md

- Outcome: `fix code`
- Assessment: You launch into a new checkout, are asked about YOLO, and answer with the guarded option. If the planned
  folder was taken in the meantime, the session starts in a different new folder than the one you were shown, without
  telling you. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/view/yolo_question.rs (about 305-319) sends the guarded answer through submit_or_wait_for_preview
  (launcher/view/checkout.rs:417) without the folder it had shown. The wait then starts on any successful preview
  (checkout.rs, about 479). The path comparison in submit runs only for the YOLO answer. The question already stores the
  folder it showed, unused here. checkout_tests.rs:2258 covers the wait and launch but not a changed folder; 2284 covers
  only a taken base name. Bucket: `other`. `other` fits: the folder is new and empty of the user's work, so nothing is
  lost. What settles it: R-JKVMN: "A connected checkout retry uses the first request's directory; only an answer that
  starts a wake from a frame offering allocation after wake may use another." R-3AJV4: "never auto-submitting or picking
  another directory".
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Carry the folder shown with the question into the wait. If the new preview names another folder,
  do not launch and show the existing message that the checkout folder changed. About 45 lines, tests included. Size
  gate: if the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue
  removal or the changelog fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## failed-checkout-preview-says-wait.md

- Outcome: `fix code`
- Assessment: You launch into a new checkout of a repository, and working out its folder fails. The launcher shows the
  error but also says the folder is pending and to wait for it. Nothing is being retried, so waiting never ends until
  you change something. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/request.rs about :512 gives the same wait message, "Wait for the checkout folder path to load before
  launching", for a waiting and a failed preview. launcher/view/checkout.rs:1155-1156 shows "(preview pending)" for
  both. launcher/latest.rs `follow` asks again only when its key changes. The Folder line does show the host's error
  (about :1092). A retry counter exists (`checkout.retry`, about :314), bumped only by `recheck_checkout_root`. A doc
  comment describes the shared wording as deliberate. Bucket: `other`. `other` is right: the real error is visible and
  choosing again recovers.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Give the failed state its own refusal that says to choose the repository again, or add a Retry
  that uses the existing retry counter. About 50 lines, tests included.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## dropped-checkout-launch-gives-no-reason.md

- Outcome: `fix code`
- Assessment: You press Launch for a new checkout and it waits for the folder to be worked out. If that fails or is
  overtaken by a change, nothing starts and no message says your launch was dropped. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. launcher/view/checkout.rs: an overtaken wait returns with no
  refusal (about 474-475), and a failed preview builds a refusal only after a wake (about 480-486). Showing the prepared
  launcher (launcher/launch.rs, about 346) adds no words of its own. Bucket: `other`. `other` fits: nothing starts and
  nothing is lost.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Return a short refusal sentence for a failed or overtaken preview in every case and show it where
  launch refusals appear. About 55 lines, tests included.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## second-launch-press-contradicts-answered-launch.md

- Outcome: `fix code`
- Assessment: You press Launch while the checkout folder is still being worked out, so the launch waits. If you press
  again, a message says to wait before launching, though your first press still counts. The session then starts but does
  not open, as if you had moved on. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/view.rs:1581 `press_at` checks only the two pending answers, not a launch already waiting for its preview.
  The second press shows the wait refusal without cancelling the waiting launch, which `settle_waiting_launch`
  (launcher/view/checkout.rs) later sends with the first press's mark. `has_moved_on` (focus.rs:336) compares input
  counts, so the second press counts as moving on and the session is not opened. `launch_busy` does not include the
  waiting launch. Only one session is created. Not verified: Not reproduced; it follows from reading the code. Bucket:
  `other`. `other` is right: one session starts, as asked.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Ignore a second press while a launch is waiting for its preview and show Launch as busy, or let
  the newer press take over the waiting launch. About 40 lines, tests included.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## container-build-status-checks-forever.md

- Outcome: `fix code`
- Assessment: You choose a container recipe that the host no longer lists, for example because it was deleted. The
  launcher keeps saying it is checking the recipe's status, although no answer is coming. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. place_note (launcher/view/placement.rs:254, about 249-290) shows
  the checking text whenever there is neither a place nor an error, and leaves early only for a missing host.
  launcher/view/destination_rows.rs:99-133 can give an empty recipe name. The helm leaves out rows for deleted or
  unsupported recipes (crates/farhelm-helm/src/hosts.rs:6287), so a complete answer can still have no row. Bucket:
  `other`. `other` fits.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Show the checking text only while an answer is still due. With no recipe chosen show nothing, and
  with an answer lacking the recipe say it is not available on that host. About 30 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## restart-with-omits-changed-marks.md

- Outcome: `fix code`
- Assessment: You use Restart with to change a session's setup, and the form marks each setting you changed. If you
  change the custom permission flags or the wrapper command, no mark appears, so the form looks as if they are
  unchanged. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/view/changed.rs:25-32 lists only model, effort, permissions, command, YOLO and resume. Its permissions
  comparison (83-87) looks at the mode only, so edited Custom flags compare equal. The changed_marker callers
  (model_field.rs:365, choices.rs:245/250/296, view.rs:2406/2449/2638) include neither the flags editor nor the wrapper
  editor. Bucket: `other`. `other` fits: the values themselves are visible, only the mark is missing.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Add changed marks for the wrapper and for Custom flags, drawn beside their editors. About 60
  lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## app-switch-wipes-typed-model.md

- Outcome: `fix code`
- Assessment: You start typing a model name in the launcher and switch to another app to look up the exact spelling.
  When you come back, what you typed is gone. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. vendor/gpui/src/window.rs (about 4346-4385) sends focus and blur events when the window is activated or
  deactivated. The launcher subscribes the model field to both (launcher/view.rs, about 907-920). model_blurred
  (launcher/view/model_field.rs:152) closes the list and resets the text to the current choice, and model_focused (143)
  empties the field, clears any error and opens the list. The chosen model itself is unaffected. Not verified: Read from
  source only; not observed in a running window. Bucket: `other`. `other` fits: only a few typed characters are lost.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: Ignore focus changes caused by the window losing or regaining activation, so the typed text and
  list state stay as they were. About 50 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## model-list-does-not-reopen.md

- Outcome: `fix code`
- Assessment: You pick a model and then want a different one. Clicking the field again or pressing Down does nothing;
  you have to type something or leave the field and return. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. launcher/view/model_field.rs opens the list only when the field gains focus (143) or its text
  changes (158). model_arrow (168) acts only while the list is open. Focus stays in the field after a pick, as
  launcher/view_tests.rs (about 2432) shows, so neither route fires. A test comment says typing rather than a click
  reopens the list, so the click half was carried over from the old interface. The folder field's arrow handler
  (folder_list.rs:203) does open its list. Bucket: `other`. `other` fits by harm, but it is the most commonly met item
  in this batch.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Open the list on a click in the already focused field and on Up or Down while it is closed, as
  the folder field does for the arrows. About 45 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## model-typing-joins-harness-default-label.md

- Outcome: `fix code`
- Assessment: After closing the model list the field reads "Harness default" or the current model. If you keep typing,
  your text is added to those words, and Enter stores the combination as a model name, which the launch then rejects or
  passes on to the agent. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. close_model_list
  (launcher/view/model_field.rs:282) writes the displayed name into the text field while focus stays there. model_typed
  (158) does not empty it, so typing extends it. Enter with no matching row is taken as a custom model and stored
  unchecked. The helm refuses names with spaces (crates/farhelm-helm/src/launches.rs:1590-1607), which catches "Harness
  default" joins, but a join such as "gpt-5opus" would pass that check. Bucket: `other`. `other` fits: the wrong name is
  visible in the field.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: Select or empty the displayed text when typing starts again after a pick, so new typing replaces
  it. About 35 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## model-refusal-outlives-its-fix.md

- Outcome: `fix code`
- Assessment: You type a model that belongs to another agent and get an error. You fix it by choosing the right agent,
  resetting, or applying a template, but the error stays, and Restart with still refuses and asks you to choose a model.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The error is cleared only inside
  launcher/view/model_field.rs (144, 159, 220, 250, 263, 307). Choosing an agent, resetting the choices and applying a
  template (view.rs:1189) change the draft without clearing it. The field counts as pending while an error is set (138),
  so Restart with refuses with "Choose a model before restarting". The field's own comment says the error is "cleared by
  the next completed choice". Bucket: `other`. `other` fits: focusing the model field clears it.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Clear the model error whenever a completed choice changes the agent or the model, whichever
  control made it. About 35 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## busy-wake-minute-limit-untested.md

- Outcome: `fix code`
- Assessment: When you start a sleeping host that keeps answering that it is busy, Farhelm should stop retrying after
  about a minute and say so. If a later change broke that limit, the launch could wait much longer or give up too soon,
  and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/wake_tests.rs:801 sends one busy reply, one retry, then a new suspension; :1058 sends one busy retry then a
  refusal. HostBusy appears only there (:810, :1069). The give-up text "stayed busy for" occurs only at
  launcher/launch/wake_state.rs:251 and in no test. Rules read: R-6J06Y, R-4EK5D. The current code looks right; only the
  coverage is missing. Paths under crates/gui/farhelm-gui/src/. Bucket: `other`. `other` is right: a missing test over
  code that reads as correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test that keeps answering busy past the limit, and checks that a quiet period does not use
  up the limit. A single give-up test would be cheaper, about 30 lines. About 60 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## launch-without-setup-does-nothing-silently.md

- Outcome: `fix code`
- Assessment: The launcher offers an optional setup step, and you choose to launch without it. If the form is not ready,
  for example because the command is empty, the question disappears, nothing launches and no reason is given. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/view/hook_question.rs:343,
  continue_launch, clears the question and, when the form cannot launch, speaks only if a setting was saved (about
  371-395). It also never marks the form as pressed, so the form's own missing-field messages stay hidden. Easiest
  route: the Command tab with a blank command and an agent type that has the setup step. Bucket: `other`. `other` fits:
  pressing Launch again shows the problem.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: When the answer cannot launch, show the same reason or missing-field marks that the Launch button
  would. About 40 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## woken-host-needing-user-told-to-wait.md

- Outcome: `fix code`
- Assessment: You launch on a sleeping host, and once awake it needs something from you, such as signing in or an
  update. The launcher says to wait for it to reconnect. Waiting never helps, and nothing there says what to do.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/wake_state.rs:105-116 maps
  sign-in needed, version mismatch, identity mismatch, owned elsewhere, unverified identity, duplicate, deleting and
  retired to one unavailable state, worded about :237 as "This host is unavailable. Wait for it to reconnect before
  launching." The Hosts panel has the right advice for most of these (hosts/identity/phase.rs:700-740, such as "Choose
  Sign in to try again."). Bears on R-7H7DZ, R-0GZCQ, R-ZXJSR and R-39HEM. Not verified: How often a resumed sandbox
  ends in one of these states. Bucket: `other`. `other` is right: the Hosts panel shows the real state.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Show the advice the Hosts panel gives for the state, or say that the host needs attention and
  point to Hosts. About 50 lines, tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## enter-on-hook-agent-chip-never-launches.md

- Outcome: `fix code`
- Assessment: You tab to an agent in the launcher and press Enter, which normally picks it and launches. For agents that
  have an optional setup step, the press only picks the agent; the launch is dropped silently, and pressing Enter again
  does the same. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/view/choices.rs:121 chooses the agent and starts a read of the setup setting (hook_question.rs:169).
  components/mod.rs:527-546 runs the choice and then the launch in the same call, so the launch finds that read still
  pending and returns. When the read answers it only clears the question; it does not resume the launch. Each further
  Enter starts a new read. A user who has dismissed the setup hint does not hit this. Bucket: `other`. `other` is
  acceptable since the Launch button still works, though this is one of the more noticeable items here.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Either remember the press and launch when the setting read finds nothing to ask, or skip the read
  when the same agent is already chosen and its setup is known to be on. About 60 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## replace-with-checkout-hint-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: When you replace a session, the launcher may mention that its folder is a checkout Farhelm manages. The
  test that this never appears for an ordinary folder would pass even if it did, so a false hint could ship unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/replace_with_tests.rs about
  :221 `replace_with_of_an_unmanaged_source_has_no_checkout_hint` uses folder /home/user/src/a while the fixture's real
  folder is /home/user/src/widgets (http-contract/session-list.json:8). The hint (launcher/view/checkout.rs about
  :875-890) needs those to match or the folder check to be answered, and the test does neither, so no hint appears
  whether or not the source is managed. The file already has `answer_folder_check` (:142) and `source_in_checkout`
  (:115). Bucket: `other`. `other` is right: the shipped behavior is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Answer the folder check in the test with the existing helper, so that only the missing checkout
  explains the absent hint. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## neon-search-agent-choice-untested.md

- Outcome: `fix code`
- Assessment: Typing "neon" in the launcher's search should pick that model together with the right agent. If a change
  made it pick the wrong agent, no test of the search would notice. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. launcher/search_tests.rs has the neon model only at :1536, in a hand-built row that tests
  its label. search_view_tests.rs:2600 searches `gemini` with the agent already chosen. The Model field's own handling
  of `neon` is tested (model_tests.rs:266-275, view_tests.rs:3108), but that is a different control. The search picks
  the agent as the chosen one or else the model's own. R-5N5HH promises the behavior. Bucket: `other`. `other` is right:
  the shipped behavior is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a search test for `neon` with no agent chosen and with each Antigravity agent chosen, using
  the existing helpers. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## history-search-says-no-match-while-unread.md

- Outcome: `fix spec+code`
- Assessment: You search the launcher for a folder or recent setup you know you used. If the host's history is still
  loading or failed to load, it says that nothing matches, so you conclude the entry is gone. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. launcher/search.rs:950 `empty_message` has fixed no-match texts for
  folders and recent setups. The search receives history as present or absent, without whether it is loading or failed.
  launcher/view/history.rs gives nothing while history is unread, failed or the host is not connected, and
  `follow_environment_history` drops errors. search_tests.rs `no_history_offers_no_history_rows` pins "No folder
  matches" for that state. R-PZ31S and R-0GZCQ bear on it. Bucket: `other`. `other` is right: misleading, with nothing
  lost.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-PZ31S.
- Completion criteria: Pass the history's state to the search and say loading, failed or not connected instead of no
  match, as repositories and templates do. About 90 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## shell-chosen-search-cannot-switch-to-grok.md

- Outcome: `fix code`
- Assessment: You have a plain shell selected in the launcher and type "grok" to use that agent instead. The search says
  that no model matches and suggests a custom model, though a shell has no model. You have to change the type by hand.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/search.rs:634: when a word
  names both an agent and a model family and something is already chosen, the search treats it as a model query. Bash
  and Zsh count as a chosen agent, but no model is offered for them (crates/farhelm-proto/src/launcher.rs:51), so the
  list is empty with "No model matches. Enter a custom model ID in the Model field instead." `opus` similarly falls
  through to the session name row. R-5N5HH: the word "chooses that agent if none is selected"; R-8TXJ4: "A shell launch
  has no agent, model...". Bucket: `other`. `other` is right. The related
  trailing-retired-grok-launcher-search-hides-grok-build.md is in `high` because it affects more people.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Treat a chosen shell as no agent when deciding whether the word names an agent or a model. About
  20 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## effort-word-names-session-while-models-load.md

- Outcome: `fix code`
- Assessment: You open the launcher, type "high" to set the effort level, and press Enter before the model list has
  loaded. The session gets the name "high" and the effort stays unchanged, with nothing saying that the list was still
  loading. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/search.rs:780 takes
  effort levels from the model list and treats an unloaded list as empty, so no effort row exists, and with an agent
  chosen the text falls to the row that names the session. `empty_message` (:950) has a loading text for models but not
  for effort. Words naming a model family are guarded by an early return. The test
  `effort_rows_follow_the_agent_and_its_model` covers the unloaded list only with the explicit `effort:` form. Bears on
  R-CZ78B and R-PZ31S. Not verified: How long the window lasts; probably short, but it lasts as long as the list cannot
  be loaded. Bucket: `other`. `other` is right: the name is visible and can be changed.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: While the model list is unread, show a loading message for known effort words instead of the name
  row, and add a loading text for the effort search. About 50 lines, tests included.
- Execution: planned in `plans/queue/launcher-finds-agents-and-models.md`

## refused-side-column-row-silent-on-enter.md

- Outcome: `fix code`
- Assessment: In Replace with or Restart with, you move to a greyed-out recent setup with the keyboard and press Enter.
  Nothing happens and no reason appears, though hovering with the mouse explains it and picking the same setup from
  search results does too. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/view/search/start.rs:143-145 gets the reason from row_disabled (launcher/view/search.rs:523) and drops it.
  take_search_row (search.rs:441) stores the same reason and shows it. The test at launcher/recents_view_tests.rs:757
  checks the hover text and that Enter changes nothing, but not that Enter says why. Bucket: `other`. `other` fits.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Show the reason under the search field on Enter, as search results do, leaving the disabled
  state's accessibility aside. About 15 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## refused-search-row-unreadable-on-highlight.md

- Outcome: `fix code`
- Assessment: You move to an unavailable result in the launcher's search with the arrow keys. It gets the blue highlight
  but keeps its grey text, so you can hardly read which result you are on. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. typed_choice (launcher/view/search/start.rs:594, about 618) picks text colors as if
  the row were not highlighted whenever it is disabled, while the row is still filled with the accent color and drawn at
  reduced opacity. theme.rs gives the grey 0x4f5a70 on 0x4a63d8 in light mode and 0xa2aabb on 0x5268d0 in dark mode. Not
  verified: The finding's contrast figures (about 1.3:1 light, 2.1:1 dark) are the reviewer's; I did not recompute them
  or render the row. Bucket: `other`. `other` fits.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Use the highlighted text colors whenever the row is drawn with the highlight fill, disabled or
  not. About 12 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## retired-container-refusal-hidden-on-command-tab.md

- Outcome: `fix code`
- Assessment: With the launcher on its Command tab, you click a recent setup that used a kind of container Farhelm no
  longer supports. It is refused, but the explanation is only shown on the Agent tab, so the click seems to do nothing.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/view/search/start.rs:163 stores
  the reason in a notice that is drawn only at the end of the agent fields (launcher/view.rs, about 2290). The command
  fields never draw it, and one agent branch returns before reaching it. The test at launcher/recents_view_tests.rs:853
  covers the Agent tab only. Bucket: `other`. `other` fits: only old saved setups are affected. What settles it:
  R-TWC9W: "Retired container selections in a stored setup are dropped or refused, with an explanation."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Show the reason under the search field, as typed search already does, so it appears on both tabs.
  About 25 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back to the
  maintainer.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## recent-setups-vanish-for-other-spelling.md

- Outcome: `fix code`
- Assessment: You reach the same project folder by two paths, such as a link and the real location. With the older
  spelling in the launcher, your recent setups for that folder disappear, though they are for the same place. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. launcher/recents.rs:94 `canonical_destination`
  finds the real folder only by comparing with the one spelling kept for display, and the filter at :169-189 then
  compares real paths. crates/farhelm-helm/src/store.rs:155-170 replaces that spelling with the newest one used, so an
  earlier spelling stops matching. The test `aliases_group_by_canonical_folder` covers only the matching spelling.
  R-7Y3X4: "the row that filled the form stays marked". R-WJ053's "no aliases are guessed" concerns only old rows
  without a proven path. Bucket: `other`. `other` is right: a convenience list goes missing, with nothing lost.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: Also match the typed path against the spellings recorded with the recent launches, which carry
  both the typed and the real path. About 30 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## menu-stays-open-over-scrolled-away-row.md

- Outcome: `fix code`
- Assessment: You open a session's menu, scroll the list so that row slides out of view, then click a control just
  outside the list. The control works, but the menu may stay open until you press Escape or click elsewhere. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. layers.rs close_on_outside_press (about 1637-1652)
  exempts the whole anchor rectangle, including the part clipped by the list. The tracker also records the visible part
  (Anchor.visible), but the popover keeps only the full bounds (about 1168). Rows are kept drawn up to 100 px outside
  the list (session_list.rs:312), so the hidden rectangle can lie over neighbouring controls. Paths under
  crates/gui/farhelm-gui/src/. Not verified: Which real controls lie within that hidden strip; I did not run the app.
  Bucket: `other`. `other` is right: a cosmetic leftover with an easy way out.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Exempt only the visible part of the row, with a test. About 40 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## screen-reader-focus-escapes-open-dialog.md

- Outcome: `fix code`
- Assessment: With a dialog open, someone using a screen reader can move keyboard focus to a control or a terminal
  behind it. What they type next then goes there instead of to the dialog. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. vendor/gpui/src/window.rs:8349 handles the accessibility Focus action by focusing
  the element, with no dialog check; vendor/gpui div.rs (around :3777) offers Focus on focusable elements.
  crates/gui/farhelm-gui/src/focus.rs:977 (settle_home) returns early while a focus-holding layer is open.
  `focus_is_where_dialogs_allow` (layers.rs:2034) is used only by a test invariant (focus.rs:2218) and
  templates/dialog.rs:574. This violates R-KR9GC ("Never out to the page or a terminal behind it") and R-XBPQ5, and is
  not among the gaps R-R42A3 lists. The queued plan card-presses-hit-their-target.md covers screen-reader presses and
  puts focus recovery inside dialogs out of scope. Not verified: Not run. How often real screen readers send this action
  without the user asking is unknown to me. Bucket: `other`. High if screen readers move focus this way routinely,
  because keystrokes could reach a terminal; not shown.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Either refuse or undo a focus move that lands outside the open dialog, or hide the page behind a
  dialog from assistive technology, which also stops it from being read out. About 60 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## submenu-hover-rule-cites-placement-test.md

- Outcome: `fix spec`
- Assessment: Nobody using Farhelm sees this. Someone changing how submenus open on hover would trust a test that only
  checks where the menu is drawn, so a hover mistake could look covered when that test says nothing about it. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-PQ8Y1 (layers/CONTRACT.md, about 495) cites
  submenu_help_leaves_the_parent_menu_clear, which is a pure placement test (layers/beside_tests.rs:80-103). The
  behaviour is guarded by prepare_menu_hover (layers.rs, about 1311-1336). Paths under crates/gui/farhelm-gui/src/. Not
  verified: The finding suggests two better tests, a_menu_hover_does_not_replace_an_anchored_question and
  hovering_switches_submenus_and_preserves_the_expanded_parent_highlight. I did not open them to confirm they cover the
  whole rule. Bucket: `other`. `other` is right: no user effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-PQ8Y1.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Cite the
  hover tests instead, after checking that they cover the rule. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## sidebar-help-covers-open-menu.md

- Outcome: `fix code`
- Assessment: You open a session's menu in the sidebar, then your pointer rests on another control there. Its help card
  can appear on top of the menu you are trying to use. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. layers/beside.rs, HelpEdges::place: rail help avoids open panels and list help uses keep_clear, but
  sidebar (Beside) help falls to the default arm, which returns the placement unchecked. begin_tooltip
  (layers/tooltip.rs:816) does not consider open menus, and the session menu opens beside the sidebar
  (session_list/menu.rs:332), in the same space as the help. Rules read in full: R-3Q60E, R-N5WFK. Paths under
  crates/gui/farhelm-gui/src/. Not verified: Confirmed from the source and geometry, not by running the app. Bucket:
  `other`. `other` is right: an annoyance; moving the pointer clears it. What settles it: R-3Q60E: "An open popover
  keeps its space. If the preferred card would cover it, try above, and hide the card for that frame if the popover
  still needs the space." R-N5WFK: "A beside candidate must clear the other open panels."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Apply the check that list help already uses to sidebar help, with a test. About 50 lines, tests
  included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`,
  the queue removal or the changelog fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## transcript-help-gone-after-crossing-link.md

- Outcome: `fix code`
- Assessment: You point at a chat line that has hover help, pass over a link in it, and come back to the plain text. The
  line's help may not appear again until you move off the line and back on. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. The help is attached only while no link is under the pointer
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:7254 and 7400, links.rs:966-971); table arrows have the same pattern
  (about view.rs:7850). The interface library reports a hover only when it changes
  (vendor/gpui/src/elements/div.rs:3302-3330) and keeps the old state while the listener is absent, so the help is never
  registered again (layers/tooltip.rs:504). Not verified: Follows from source; not run. Bucket: `other`.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Always attach the hover listener and let the help be empty while a link is under the pointer; a
  test for lines and one for table arrows. About 40 lines, tests included.
- Execution: planned in `plans/queue/direct-composer-keys.md`

## recovery-preference-moved-on-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: After you act elsewhere, the app must not pull keyboard focus back to an earlier control. The test for
  this would still pass if that protection were lost, so focus could start jumping unnoticed. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/focus_tests.rs around :3322-3352: the
  key press draws a frame that still shows the control, which ends the preference before the check at focus.rs:801 is
  reached (arm_preferred :770, preferred_target :796). The shipped code follows R-RW94D and R-8E0C9. Not verified: Found
  by reading; I did not remove the check and run the test. Bucket: `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Hide the control in the same update as the action, and use a mouse press instead of a key press.
  About 12 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-sessions.md`

## automatic-pick-opens-session-being-deleted.md

- Outcome: `fix spec+code`
- Assessment: You delete the open session together with another whose deletion takes longer than 20 seconds. Once the
  first is gone, Farhelm can switch you to the slow one, which then disappears under you, and the window moves again.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. selection.rs, automatic (about 211)
  chooses from visit history, then the newest, and leaves out only the session that just went. The hold for deletions
  (hold_for_deletes) depends on a Delete being in this window's store (session_list.rs, settle: any_in_flight), and the
  helm answers after 20 seconds while the work goes on (farhelm-helm/src/sessions.rs:3961, 4266), which frees it. A
  session whose sandbox is being deleted or waits for Retry is also a candidate with no batch at all. The two rules
  conflict in letter. Not verified: That the timed-out Delete is settled in the app as a refusal was taken from the
  finding. Not run. Bucket: `other`. 'other' is right: a confusing jump with nothing lost.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix spec+code`. Rules to change: R-6B2BH.
- Completion criteria: Leave out sessions whose sandbox or container is being deleted, which the app already knows.
  Optionally also remember sessions whose Delete timed out until their row goes. About 80 lines, tests included. The
  rule states the behavior.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## stop-confirm-silent-when-filter-hides-row.md

- Outcome: `fix code`
- Assessment: With the list filtered to running sessions, you choose Stop and a question opens. If the session's status
  changes meanwhile, it leaves the filtered list. Confirming then closes the question as if it had worked, but no Stop
  is sent and its terminals keep running. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  stop.rs: confirm calls send, and plain_allowed returns false with no note when the store has no row for the key; its
  other two refusals do write a note. The question outlives the row because its subject closes only when a complete,
  unfiltered listing proves the session gone (session.rs:302-330). ask_about_row (menu.rs, about 650) centers the
  question only when the row is out of the list's view; an anchored question closes with its row, so only the centered
  form is affected. The open session always keeps its row. Not verified: How a user opens the menu of a row that is out
  of view (keyboard after scrolling) was not run. Bucket: `other`. 'other' fits: rare, nothing is lost and Stop can be
  pressed again.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Freeze the session's host with the question and check that host at the answer, as bulk Stop does,
  so the Stop is sent. The smaller shape is to leave a refusal note, though it would sit on a hidden row. About 50
  lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## slow-restart-row-spinner-frozen.md

- Outcome: `fix code`
- Assessment: You restart a session and it takes a while. The session's own header shows a turning spinner, but the one
  in the sidebar can stand still, so the restart looks stuck. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. session_list.rs:975-980 (any_spinner) counts only a replacement as waiting work, while
  session_pane/header.rs:719-720 counts both restart and replacement. The row's wait line (session_list/outcome.rs:413)
  draws a spinner for both. R-N3XXK: "the sidebar row, session header and interrupted-session card share a spinner, the
  host and elapsed seconds". Paths under crates/gui/farhelm-gui/src/. Not verified: Confirmed from source, not by
  running the app; another busy row would keep the spinner turning. Bucket: `other`. `other` is right: cosmetic, the
  restart itself is unaffected.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Count a restart as waiting work in the sidebar too, as the header does, with a test. About 25
  lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## hidden-row-yolo-question-disables-header.md

- Outcome: `fix code`
- Assessment: You choose Replace from a session's menu in the sidebar, and because the host asks before launching
  without approvals, a question appears in that row. If you then filter the list or collapse the group, the question is
  no longer visible anywhere, but Stop, Restart, Replace, Clone and Delete at the top of the open session stay greyed
  out. They only say to wait for the current action, so nothing tells you a question is waiting. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. session_list/replace_yolo.rs:141-151 (shown) draws a question
  asked from the row only on the row, also when that session is open; open() at 156-158 ignores visibility, and
  menu::refused (menu.rs, 'refused') includes it, so every lifecycle action is refused. A question asked from the header
  is deliberately moved to the row when the session is not open ('must never be shown nowhere'), but there is no
  opposite case. Addition to the finding: a bulk Restart/Replace also asks on the row (replace.rs, start, doc 'asked on
  the row'), so it takes the same route. Not verified: Read from source, not run. Bucket: `other`. 'other' is right:
  confusing, but clearing the filter or expanding the group ends it and nothing is lost.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Draw a row question in the open session's header (or its card) while its row is not listed. A
  smaller alternative is to give the disabled buttons a reason that says a Replace question is waiting on the session's
  row. About 60 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## replace-yolo-answer-launches-changed-settings.md

- Outcome: `fix spec+code`
- Assessment: You restart a session with different settings, it takes more than 20 seconds, and meanwhile you press
  Replace on the same session. The question about launching without approvals describes the old settings. If the slow
  restart finishes before you answer, your approval starts the new settings, which the question did not describe.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. replace_yolo.rs:211-212: the approve
  answers take the 'Yolo => None' arm with no check, while the guarded arm (213-243) requires the same host and launch
  and otherwise leaves a note. replace.rs send_after_yolo_question (373) resends the original Replace. The helm reads
  the source live when the request arrives and copies what it finds (farhelm-helm/src/sessions.rs,
  replace_session_inner, 'Read LIVE from the owning host'). The 20-second bound that frees the session while a Restart
  carries on is at sessions.rs:3961 and restart_session (about 3535). The changed settings are ones the same user
  submitted moments earlier. Not verified: The supervisor-side order of a slow Restart with (saving the new launch late)
  was taken from the finding, not re-read. Not run. Bucket: `other`. 'other' fits: the user chose the new settings
  themselves. It would be 'highest' only if someone else's settings could take this route, which is not shown.
- Decision: One question settled 13 findings: "Should a question or approval always show everything you are agreeing
  to?" The maintainer chose "Fix all" on 2026-12-24: Every question and card shows the whole action and what it leads
  to, or says what it can't show. Where Farhelm no longer knows what was reported, it withdraws the request and says so.
  For this finding that means `fix spec+code`. Rules to change: R-WCVME.
- Completion criteria: Small shape: apply the guarded answer's host-and-launch check to all three answers, before the
  permanent one writes the host setting. Full shape: also send the expected launch with Replace, as an agent's Restart
  does, so that the host refuses a mismatch. About 50 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## new-group-dead-end-when-session-gone.md

- Outcome: `fix code`
- Assessment: You mark several sessions, choose New group and type a name. If one of them was deleted or replaced
  meanwhile, Create fails with 'no such session', without saying which. Every retry fails the same way, and after you
  cancel, your marks are gone, so you start over. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. rename.rs: `Subject::unavailable` is always false for a new group, `command` always sends the original
  list, and `save` clears the marks as soon as the request starts. The helm's `create_group` (sessions/groups.rs)
  resolves every session first and returns the first error, deliberately: 'A refused target must not leave behind a
  group that holds only part of the marked set'. Moving marked sessions to an existing group skips a missing one
  instead. Not verified: The refusal's exact words were taken from the finding. Bucket: `other`. `other` is right: a
  name and a selection are lost, both quick to redo.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Leave out sessions the current list proves gone, say so in the dialog, and switch Create off when
  none is left. A smaller alternative: clear the marks only on success and name the missing session in the error. About
  90 lines, tests included.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## naming-dialog-loses-selection-on-rename.md

- Outcome: `fix code`
- Assessment: After a quick launch, Farhelm asks for a name with the suggested one selected, so typing replaces it. If
  the agent renames its own session before you type, the new title appears unselected, and your text is added to it
  instead of replacing it. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. rename.rs:
  `new` selects all text once in naming mode; `pushed` calls `title.follow`, which sets the field's text whenever an
  untouched draft gets a different title (drafts.rs), and nothing selects it again. R-GSGD4: 'The actual created name is
  focused and fully selected'; R-W077Z says the editor's 'draft, selection, composition and source identity survive
  listing updates'. The test `the_created_name_stays_selected_through_pushes_of_its_row`, cited by R-GSGD4, pushes only
  a status change with the same title (templates/naming_tests.rs:328-348). Not verified: Where the cursor lands after
  the text is replaced (the finding expects the start), and how soon agents rename themselves after a start. Bucket:
  `other`. `other` is right: visible and easily corrected with another rename.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: After a pushed title replaces untouched text in the naming dialog, select it all again if
  everything was selected before. Add a title change to the existing test. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## required-update-consequence-not-accessible.md

- Outcome: `fix code`
- Assessment: A host needs an update before its sessions can be reached again. The sidebar shows that sentence, but
  someone using a screen reader hears the host's name and the update without the consequence. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. session_list/attention.rs draws the consequence (REQUIRED,
  about 140) as plain text in identity_line, and row_element's accessible name leaves it out, although it appends the
  setup warning for the same reason. In this toolkit a text has an accessibility role only when it has an id
  (vendor/gpui/src/elements/text.rs, about 183). attention/tests.rs:949 and :1023 pin the current names. The case is not
  among R-R42A3's known gaps, and R-X9NQB says required updates say the sessions stay unreachable. Paths under
  crates/gui/farhelm-gui/src/ unless named otherwise. Not verified: No screen reader was run. Bucket: `other`. `other`
  is right: the update itself is still announced. What settles it: R-R6TZG: "All consent, warning and status text shown
  in the desktop app is exposed to assistive technology".
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Append the sentence to the row's accessible name, as the setup warning already is, and update the
  two tests. About 20 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not
  counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item back
  to the maintainer.
- Execution: planned in `plans/queue/screen-readers-hear-changes.md`

## attention-rule-lists-unrecognized-omits-ownership.md

- Outcome: `fix spec`
- Assessment: The sidebar warns you when a host is managed by another Farhelm. The rule listing which problems appear
  there leaves that one out and names one the app cannot show, so a reader could drop the real warning as a mistake.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-JPHQX (CONTRACT/hosts-ui.md:673-676)
  lists Unrecognized and omits ownership. hosts/identity/phase.rs:6 notes that the Unrecognized phase was not carried
  over. session_list/attention.rs treats OwnedElsewhere as a problem (phase_problem, :327), with the identity cue. A
  search of attention/tests.rs found no OwnedElsewhere case. R-XJVWX already mentions an "identity or ownership
  problem". Paths under crates/gui/farhelm-gui/src/ unless named otherwise. Bucket: `other`. `other` is right: the app
  already behaves sensibly.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-JPHQX.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Correct the
  list in the rule, and add one test case for a host owned elsewhere. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## cut-session-list-wording-differs-from-spec.md

- Outcome: `fix spec`
- Assessment: When the session list is too long to show in full, the app says it is truncated. The rules quote different
  words, and also promise a warning about unsupported filters that the app no longer has. A reader could "fix" the app
  back to the old text. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The app says
  "(list truncated)" (session_list.rs, about 1497 and 1501; the sentence at session_list/filters.rs:98-99). R-39S32
  (CONTRACT/session-list.md:272, also :1225) and R-CTQCG (crates/farhelm-helm/src/ui_channel/CONTRACT.md:301) still say
  it could not be read to the end. R-CYJQ1 (session-list.md:28) and R-XDAA9 (:425) promise the unsupported-filter
  warning, which filters.rs:55 notes is gone. Test comments at filters/tests.rs (about 364-367) and order/tests.rs
  (about 741) are stale too. The app's wording was changed deliberately in #5669. Bucket: `other`. `other` is right: no
  user effect.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-39S32, R-CTQCG, R-CYJQ1, R-XDAA9.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Update the
  four rules and the stale test comments to the current behaviour. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## compact-row-hides-failed-environment-delete.md

- Outcome: `fix code`
- Assessment: With compact rows on, you delete a session's sandbox or container and the deletion fails. The session's
  row still says the host is being deleted, while the normal-size row says the deletion failed and sends you to Hosts to
  retry. You could wait for something that will not happen, unless you notice the attention list. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. row.rs:310 computes the deletion state, but only the
  non-compact branch draws it (row.rs:505-512). The compact branch draws the clock with the general cause (row.rs,
  '.children(cause.filter(|_| compact)'), and status.rs:541 maps every deleting state to 'Host being deleted'.
  compact_help uses the same cause. The attention list still shows the failure (R-4S0RT). Not verified: Not run. Bucket:
  `other`. 'other' is right: a wrong label, with the failure also shown in the attention list.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: In compact mode, name and explain the clock with the deletion's own words when there is one, and
  use them in the compact row's description. About 40 lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## narrow-row-test-cannot-see-age-pushed-out.md

- Outcome: `fix code`
- Assessment: Each sidebar row shows how long ago the session was active, also in the narrowest sidebar with a long
  title. The test that promises this would still pass if a later change pushed the age off the edge, so users could lose
  it without anyone noticing before release. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. row_tests.rs, a_long_title_directory_and_error_stay_inside_the_row_at_the_narrowest_sidebar (about 690):
  the containment loop compares text.visible_bounds, which is already clipped to the list. The title check compares with
  a track laid out after the title, and the age tracks and ages are compared only between two rows with the same long
  title. Nothing places the age inside the row or requires the title to be cut. The error-wrap and folder checks do
  work. Not verified: The clipping in the vendored drawing code was taken from the finding. The mutation was not run,
  and a long-title screenshot golden was not searched for. Bucket: `other`. 'other' is right: the shipped layout reads
  correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert that the age track's right edge lies inside the row's item, and that the painted title
  ends in an ellipsis. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-sessions.md`

## host-state-cause-test-skips-sign-in-states.md

- Outcome: `fix code`
- Assessment: When a host waits for you to sign in, its sessions' rows say so. The test meant to cover the wording for
  every host state leaves out the two sign-in states and the state where another Farhelm manages the host. A later
  change could make those rows say they are only waiting, and nobody would learn that they must act. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. status.rs:510-528 has separate words for a connection
  waiting for sign-in, sign-in needed, and a host managed by another Farhelm, and stale_cause (543-551) puts an open
  sign-in question first. row_tests.rs:396-467 asserts none of them. A search of session_list for the wordings and state
  names finds only the code and unrelated fixtures (environment_tests.rs:94, attention/tests.rs:61). Not verified:
  Whether a screenshot golden holds one of the wordings. Bucket: `other`. 'other' is right: the shipped wording is
  correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert the three missing states in that test, and add a stale row whose host has an open sign-in
  question. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## held-escape-after-drag-clears-marks.md

- Outcome: `fix code`
- Assessment: You have marked several sessions and drag one, then change your mind and hold Escape a bit too long. The
  drag is cancelled as you wanted, but all your marks disappear as well and you have to mark the sessions again.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. pin_drag.rs:994-1000 `catch_escape`
  cancels the drag and stops that one key press but does not arm the guard against repeats. focus.rs:349-377
  `note_press` lets a held repeat through when no guard is set, and ONCE_PER_PRESS (actions.rs:1118) does not list
  Escape's action. The next repeat reaches marking.rs:851-854, which clears all marks. The Shift sweep right below
  (pin_drag.rs:1004-1037) does arm it with `focus::note_closing(true, ..)`. `plans/queue/held-keys-stay-put.md` does not
  cover this: its new guard applies only when focus has moved, and here focus stays on the grip. Not verified: Not run;
  how long Escape must be held depends on the system's key repeat delay. Bucket: `other`. `other` is right: marks are
  quick to redo.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Arm the existing held-key guard in `catch_escape` when it cancelled a drag, as the sweep does,
  and extend the existing Escape test with a held repeat. About 25 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## switcher-search-misses-home-abbreviation.md

- Outcome: `fix code`
- Assessment: The quick switcher shows a session's folder as ~~/src/app. If you type exactly that, it says nothing
  matches and offers to create a new session with that name. Typing it without the ~ works. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. quick_switcher.rs `ranked` (335-363) matches the raw folder path
  only, while `result_row` draws `abbreviate_home(cwd)`. A raw /home/user/src/app contains no '~~', so any query with
  one fails. `abbreviated_path_marks` already maps between the two spellings, but only to highlight. The function's docs
  explain matching before escaping, not this case. R-KBCWJ says the row shows 'home abbreviated'; R-Z5PDW does not say
  which spelling is searched. Bucket: `other`. `other` is right: a missed search.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Match the abbreviated folder as well as the raw one and take the better result; adjust the
  highlighting for a match in the abbreviated form. About 40 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## switcher-launch-rows-silent-while-launcher-busy.md

- Outcome: `fix spec+code`
- Assessment: One session is still starting. You open the quick switcher, type a name for the next one and press Enter,
  or pick a template. The switcher closes, nothing opens, the name you typed is gone and nothing says that you have to
  wait. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. quick_switcher.rs `pick_new`
  closes the switcher first, then calls `open_new`, which returns nothing when refused (session_list.rs:1420-1435).
  `hand_off` does the same for templates and Quick launch, whose `dispatch` and `pick_from_switcher` return silently
  when `on_page` is false (templates/dispatch.rs:118-130, 400-404). The rows draw no unavailable state.
  launcher/entry.rs: New is refused while a launch is pending or a host change is in flight; quick launches also while a
  refused form waits. The test `a_refused_new_closes_the_switcher_and_returns_focus` pins the silent close.
  `plans/queue/menus-act-on-what-you-chose.md` changes when quick launches are blocked (R-BSNBS, R-QC80N) but not this
  silence. Bucket: `other`. `other` fits; it is among the more noticeable ones in that bucket when sandbox launches take
  long.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix spec+code`. In their feedback on the council's
  opinion, which doesn't change the scope, they added: "The only reason not to fix any such things would be a
  rarity/consequence versus extreme complexity tradeoff." Rules to change: R-SETXJ.
- Completion criteria: Draw those rows as unavailable with the reason other New buttons already show ('Wait for the
  pending launch to finish'), and leave the switcher open with the typed name on Enter. Do it after the queued plan that
  changes the same conditions. About 100 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## switcher-hint-says-enter-starts-session.md

- Outcome: `fix code`
- Assessment: The empty quick switcher says that typing a new name and pressing Enter 'starts a session with that name'.
  It doesn't: the New session form opens with the name filled in, and you still have to press Launch. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. quick_switcher.rs `header_hints` draws 'fix login bug ⏎ on
  no match starts a session with that name', while the same strip's screen-reader sentence says 'press Enter on a new
  name to open the session launcher' and the New row's help says '(won't start yet)'. `pick_new` only opens the form.
  R-C13SA: 'Neither a name pick nor a template pick in the quick switcher launches a session; Launch remains the user's
  action.'. Bucket: `other`. `other` is right: wrong wording, quickly noticed.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Change the visible words to match the screen-reader sentence, for example 'on no match opens New
  with that name'. About 6 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## local-host-named-two-ways.md

- Outcome: `fix code`
- Assessment: Farhelm calls the computer it runs on "Local (this machine)" in some places and "this machine" in others,
  such as when renaming or restarting a session. If you search for "local" in the quick switcher, its sessions are not
  found by that name. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The helm names an
  unaliased local host "this machine" (crates/farhelm-helm/src/aggregate.rs about :134), and hosts/identity.rs about
  :107 `named` turns that into "Local (this machine)". The raw name is used in launcher/view.rs `target()` (about
  :2150), session_list/outcome.rs about :380, session_list/rename.rs about :707, session_pane/unavailable.rs `notice`
  (documented as keeping the old wording) and quick_switcher.rs:350 and 1587-1602, where the search matches only the raw
  name. session_list/bulk.rs:357 uses the full name. The skipped rows in session_list/bulk_environment.rs:140 belong to
  trailing-bulk-env-skipped-rows-raw-host-name.md. R-Y12FT: other surfaces "keep the display name"; R-TNNA4, R-0380F and
  R-KBCWJ also bear on it. Not verified: Which name approval cards show. Bucket: `other`. `other` is right: naming only.
  Fix it together with trailing-bulk-env-skipped-rows-raw-host-name.md.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Use the shared name in each of these places and let the quick switcher's search match it. About
  110 lines, tests included.
- Execution: planned in `plans/queue/launcher-environments-explain.md`

## environment-sessions-show-internal-resource-name.md

- Outcome: `fix code`
- Assessment: The sidebar calls a session's own sandbox 'dev sandbox'. The quick switcher, the Rename dialog and the
  'Restarting on …' line show a long generated name such as 'farhelm-sess-…' instead, and typing 'dev sandbox' in the
  quick switcher does not find the session by its sandbox. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. quick_switcher.rs `result_row` draws and `ranked` searches `row.host_name`; outcome.rs `wait_line`
  draws it too; rename.rs `session_context` formats it directly. The helm fills it with the resource's own name for
  containers and cloud sandboxes without an alias (aggregate.rs:121-143). The sidebar replaces it on purpose (row.rs
  `meta_line`: 'An environment session's host goes by its environment's name ("dev sandbox"), not the registry's'),
  through `Environment::label`, which environment.rs says is for the row, details bar and menu header. R-9V9W1: 'A
  sandbox session's host label is `<recipe> sandbox`'. R-3YMM2 keeps exact names only where they identify the resource.
  Not verified: What follows the prefix in the generated name; if the recipe is in it, searching for the recipe alone
  may still match. Bucket: `other`. `other` is right: a confusing label; title and folder still identify the session.
  Overlaps with `local-host-named-two-ways.md` in the queue.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Use the sidebar's label in all three places through one shared helper. In the switcher also
  search it, and decide whether the generated name should stay searchable. About 90 lines, tests included.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## switcher-template-highlight-moves-on-push.md

- Outcome: `fix code`
- Assessment: In the quick switcher you type tl: and move down to a template. If an agent adds or removes a template
  just then, the highlight ends up on its neighbor, and Enter opens the New form filled from the wrong one. Nothing
  starts until you press Launch. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  quick_switcher.rs: in the ordinary switcher the selection is a row position (`rows.selected(self.selected)`), and
  `pick_selected` looks that position up in a freshly read template list. The Cmd+J list keeps the chosen name instead
  (`chosen`, R-WN9TW). Clicks carry the name. Closing New undoes the result. Not verified: Not run. Bucket: `other`.
  `other` is right: nothing launches by itself.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Remember the chosen template by name in tl: mode too, reusing what Cmd+J does. About 50 lines,
  tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## cmd-j-choice-lost-after-failed-template-read.md

- Outcome: `fix code`
- Assessment: You open the template list, move to a template, and at that moment Farhelm briefly fails to load
  templates. When the list comes back, the first template is highlighted instead of yours, and Enter starts a session
  from that one. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. quick_switcher.rs:
  `chosen` returns None while the templates cannot be listed, and render stores that unconditionally
  (`Mode::Templates => self.choice = self.chosen(&listed)`), so one failed frame erases the choice and recovery falls
  back to the first row. R-WN9TW: 'The Cmd+J list keeps its choice as a template name, so a pushed change never hands
  Enter to another template.'. Not verified: How often a template read fails in practice; the known causes are a
  database error or a stored template this version cannot read, and the second does not pass by itself in seconds.
  Bucket: `other`. `other` is right: an unwanted session, with the changed highlight on screen.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Keep the remembered choice while the templates cannot be listed; add a test that turns the list
  unavailable and back. About 25 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## switcher-pick-of-gone-session-is-silent.md

- Outcome: `fix code`
- Assessment: You open the quick switcher, and while it is open an agent deletes or replaces one of the listed sessions.
  You pick that one: the switcher closes as if it had worked, but the session you were in before is still open, with no
  message. If the sidebar was filtered, the filter is reset too. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. quick_switcher.rs `pick` uses the listing read when the switcher opened and calls
  `selection::switch_to` without asking whether the session still exists, although `session::listing_proves_gone`
  (session.rs) can prove it. selection.rs `settle` then drops the missing selection and `automatic` picks from the visit
  history. filters.rs:511-531 `pick_hidden` returns true for a row the filtered listing lacks, so the filters go back to
  All. Not verified: Which session ends up open and where focus lands were followed in the source only. While a filter
  is on, Farhelm cannot prove the session gone at the moment of the pick. Bucket: `other`. `other` is right; typing into
  the wrong agent needs the user to miss which session is shown.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: At the pick, if the current list proves the session gone, keep the switcher open, say 'That
  session is no longer available' and drop the row. With a filter on, either accept the gap or ask the helm first. About
  70 lines, tests included.
- Execution: planned in `plans/queue/launcher-lists-stay-steady.md`

## rail-toggle-saves-opposite-of-label.md

- Outcome: `fix code`
- Assessment: You press Collapse on the host rail in the instant after an earlier choice failed to save. The rail stays
  or becomes expanded instead, and that is remembered. Pressing once more puts it right. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. host_rail.rs foot(): the button takes its name from the drawn
  state, but its handler calls `toggle_rail` with no value; expansion.rs:113 computes `!self.shown(cx)` when the handler
  runs. queued_preference.rs falls back to the stored value after a refused save, which is the route. It needs a refused
  preference save and a press before the next frame. Not verified: Not run. Bucket: `other`. `other` is right.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Pass the wanted state from the drawn button to the save. Two quick presses would then both ask
  for the same state, where today the second undoes the first. About 25 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## rail-tooltip-drops-build-string-isolation.md

- Outcome: `fix code`
- Assessment: You hover over a host that runs a newer Farhelm. If that host reports a version containing right-to-left
  letters, the words around it, including the advice on what to update, can appear in the wrong order. Real Farhelm
  versions never contain such letters, so it takes a modified host. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. host_rail/status.rs:91-94 appends `phase::hover(&host.state)` to a plain string;
  phase.rs:207-239 builds a proper host sentence but returns only its flat accessible name; host_rail.rs avatar() adds
  the result through `.text(...)`, as the app's own words. R-N9C6S: 'Host text is never concatenated with the app's
  words in any other way than a host sentence.' Invisible and direction-control characters are still escaped, as
  phase.rs's own docs say, so only ordinary right-to-left letters keep their effect. Not verified: The visual reordering
  is inferred, and the helm passing the version through uncleaned was not re-read. Bucket: `other`. `other` is right:
  display only, and only a tampered host could cause it, against its own tooltip.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Have the rail's status words build a host sentence instead of a string, so the version stays
  isolated; extend the existing isolation test to a too-new host. About 60 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## avatar-sign-in-words-hide-connected-phase.md

- Outcome: `fix code`
- Assessment: Farhelm wants to update a connected host and needs you to sign in for that. Until you answer, hovering
  over the host says only 'Waiting for sign-in', as if it weren't connected, although its sessions work and its dot is
  green. A screen reader user gets no hint that it is connected. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. host_rail/status.rs:69-72 lets any sign-in status replace the connection words. sign_in.rs:51-63
  returns Waiting whenever a question targets the host, whatever its purpose. provisioning/automatic.rs:169-176 admits
  connected hosts with an older build, and 258-272 starts a sign-in when the plan needs one. R-CF9KE and R-8E8QE: the
  avatar 'always shows its host's connection state, with name and phase on hover and to screen readers'. R-9ZQ3Y's
  precedence for sign-in is about attention rows. Not verified: Not observed running; how many setups need a separate
  sign-in for an update is unknown. Bucket: `other`. `other` is right: misleading words, nothing breaks.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Keep the connection words and add the sign-in words when the connection itself is not what waits
  for sign-in ('Connected; waiting for sign-in'). The alternative is to state in the rules that sign-in replaces the
  words on the rail too. About 40 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## avatar-marks-test-ignores-sign-in-key.md

- Outcome: `fix code`
- Assessment: The amber key on a host tells you it needs a sign-in. A future change could make that key vanish, or
  appear on every host, and ordinary test runs would still pass; only the separate screenshot comparison might show it.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. host_rail/tests.rs,
  `each_avatar_draws_its_dot_and_names_its_phase` promises 'its connection dot and no other mark' but lists only the
  update, ring and warning marks. A search of the desktop app's source finds the key's test selector only where it is
  defined (host_rail/status.rs:203). R-GN80N is `enforced_by: review`. Not verified: That the screenshot scenes would
  catch it; the pictures were not looked at. Bucket: `other`. `other` is right: a test gap with no known defect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the key to the marks that test expects to be absent, and a small case with a sign-in question
  open that expects it. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## one-cpu-shown-as-plural.md

- Outcome: `fix code`
- Assessment: When an environment has a single CPU, two places in Farhelm say '1 CPUs'. Other screens say '1 CPU'
  correctly. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/environment_ui.rs:1086 and crates/gui/farhelm-gui/src/hosts/identity/phase.rs:352-355
  always use the plural. environment_ui.rs:381 and crates/farhelm-helm/src/environment/mod.rs:624 handle one CPU
  correctly. One CPU is an allowed setting (crates/farhelm-proto/src/recipes.rs:873). Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Use one small shared helper for the CPU count in both places, with a test. About 25 lines, tests
  included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## right-to-left-row-cut-to-few-characters.md

- Outcome: `fix code`
- Assessment: In a directly integrated agent's session, a long folded line in Hebrew or Arabic can be cut to its first
  few characters although there is room for much more. The reader cannot tell what the line says without opening it.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/host_text.rs:747 (`folded_title`) finds the cut with `index_for_x` (vendor/gpui
  line_layout.rs around :250-263), which walks glyphs in visual order. In right-to-left text the glyph at the right edge
  is an early character, so the cut lands near the start. The function's comment knows about right-to-left text but
  handles only a prefix that is too long. Caller: direct_agent/view.rs around :6774. R-Z6HX9 allows a cut only at the
  pane's edge. Not verified: Read from the Linux text path; not run. The glyph order on macOS was not checked. Bucket:
  `other`.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Search for the longest prefix whose measured width fits, instead of asking which character is at
  the edge. About 45 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## notifications-panel-not-keyboard-scrollable.md

- Outcome: `fix code`
- Assessment: You use Farhelm by keyboard and open a long list of notifications. Entries that have no button cannot be
  brought into view, so you may be unable to read them without a mouse. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. rail_notices.rs (about 597) only wraps the body in a scroll region; it adds no
  keyboard stop and no scrolling from its controls. The panel's own buttons are outside the scrolling body, and entries
  for a deleted session or a resolved announcement have no control to focus. R-W4PPP: "Every scrollable region can be
  reached and scrolled by keyboard alone". R-R42A3 lists only the session bell's list as a known gap and calls a gap "a
  known drift to fix toward the rule". Paths under crates/gui/farhelm-gui/src/. Bucket: `other`. `other` is right: a
  real accessibility gap, but only with a long list.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Give the panel the shared keyboard scrolling keys, ideally together with the session bell's list.
  Alternatively make its body a keyboard stop. About 40 lines, tests included.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## trash-delete-warning-never-clears.md

- Outcome: `fix spec+code`
- Assessment: You delete checkouts from Trash on a slow host and the answer takes too long. The deletion finishes anyway
  and the checkouts leave the list, but Trash goes on saying that it could not confirm the deletion, and its button that
  some checkouts could not be deleted. Nothing you can press clears it until you restart the app. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. trash.rs `deleted` turns an answer that is no report into one
  unconfirmed notice for the sent checkouts (listing.rs record_outcome, Err arm). Only a later delete report naming the
  same checkouts shrinks it, or the host leaving the registry (trash.rs:246-247). `listed` (trash.rs:346-378) never
  touches notices, and Delete, Retry and a new Delete all can name only listed checkouts. The words are at
  dialog.rs:1148-1151 and listing.rs:623. The timeout route is designed (R-S3KCS, and the DECISION comment on
  `deleted`). Not verified: How often a host exceeds the 20-second wait. Not run. Bucket: `other`. other is right: the
  listing is correct and nothing is lost.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix spec+code`. Rules to change: R-77RVK, R-B2D43.
- Completion criteria: Let a successful listing taken after the delete clear an unconfirmed notice for checkouts it no
  longer lists, only for a host that reports accepted removals and never for a refusal, as the helm already does for its
  own notices (R-W86AT). Or add a dismiss button, which also covers refusals. About 90 lines, tests included. The rule
  states the behavior.
- Execution: planned in `plans/queue/trash-counts-and-warnings.md`

## trash-help-names-one-freeing-host.md

- Outcome: `fix code`
- Assessment: You choose Delete all in Trash with checkouts on several hosts. Hovering the Trash button says that space
  is being freed on one host only, until each of the others has answered, which can take up to 20 seconds on a slow one.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. trash.rs:419-428 keeps a single
  `deleting` host and overwrites it for each host with a delete in flight, so the last one in order wins. listing.rs
  HostSnapshot::freeing counts only that one or a host already reporting removal. delete_batches starts one request per
  host together. The dialog's card rule (dialog.rs shows_host_section) uses the same single value. Not verified: Not
  run. Bucket: `other`. other is right: incomplete status text for seconds. What settles it: R-E07VN
  (session_list/CONTRACT.md): the icon bobs "while requests are pending or a connected host's last listing reports
  removal" and "Its tooltip names the hosts freeing space". The code itself counts a host with a delete in flight as
  freeing space, but can hold only one.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Keep whether a delete is in flight on each host's own snapshot instead of one host id, with a
  two-host test. About 45 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs,
  not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item
  back to the maintainer.
- Execution: planned in `plans/queue/trash-counts-and-warnings.md`

## trash-reading-shown-as-failed-check.md

- Outcome: `fix code`
- Assessment: You hover the Trash button right after starting Farhelm, or while a host is freeing space. It says that
  some entries or hosts couldn't be checked, although nothing failed and Farhelm is only waiting for an answer. While
  space is being freed, the text flips back and forth every few seconds. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. listing.rs `summary` uses the failure wording whenever all_ready() is false, and
  all_ready is false while any reachable host's read is out. Every read sets that, the three-second rechecks of a
  removing host included (trash.rs `read`, `listed`). `help` repeats it, and `summary` is the button's spoken name.
  trash/tests.rs:609 and listing/tests.rs:537 pin the words for a host that has not answered yet; neither cites a rule
  for them. Not verified: Each spell lasts about one round trip, so on a fast link it may be too short to notice; not
  observed. Bucket: `other`. other is right: a false status text without effect on what is deleted.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say that hosts are still being checked while a first answer is awaited, keep the settled wording
  during a recheck whose last listing is held, and keep "couldn't be checked" for failed reads and unchecked entries.
  About 60 lines, tests included.
- Execution: planned in `plans/queue/trash-counts-and-warnings.md`

## delete-all-repeats-running-trash-removals.md

- Outcome: `fix spec+code`
- Assessment: You empty Trash and open it again while a large folder is still being removed. It offers Delete all for
  that same folder and warns that its work will be lost. If the removal finishes before you confirm, Trash says that the
  checkout could not be deleted, and that message stays until you restart the app. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. listing.rs `batch` puts every listed checkout in, with no look at
  `removing`; `entry_target` just above does refuse such a row. An accepted row stays listed until a later listing
  (R-548ED). The host treats an id still in its queue as already accepted (trash_remover.rs `select`), but answers an id
  with no record left with a refusal (checkout_trash.rs:678-689), which record_outcome keeps for good. Not verified: The
  timing (a removal finishing between the last recheck and the confirmation) was not observed. Bucket: `other`. other is
  right: those folders were already accepted for deletion.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix spec+code`. Rules to change: R-ADFJ2.
- Completion criteria: Leave checkouts already being removed out of the bulk delete and its count, and offer no Delete
  all when nothing else is listed. About 50 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/trash-counts-and-warnings.md`

## delete-all-question-outlives-trash.md

- Outcome: `fix code`
- Assessment: The Delete all question is open in Trash when everything it names disappears, because an earlier deletion
  finishes or another Farhelm window empties it. The question still asks to delete checkouts that no longer exist. If
  you confirm, Trash then says that they could not be deleted, and that message stays until you restart the app.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. dialog.rs render works out
  `subject_gone` from the host that asked, which is empty for the global question, so only a host's own question closes.
  delete_batches (trash.rs:571-603) checks only busy work and connections. The host answers each unknown id with 'no
  recorded archive with this id; nothing was touched' (checkout_trash.rs:678-689), which record_outcome keeps as a
  refusal that no later delete can name. The host-question test is
  a_host_question_releases_trash_when_its_targets_are_gone (dialog/tests.rs:861); nothing covers the global one. Not
  verified: Not run. Bucket: `other`. other is right: the checkouts were already gone. What settles it: R-2805S: "Each
  dialog, menu, popup list or confirmation goes away ... when the thing it is about is gone", and the maintainer's
  2026-11-24 decision on the same dialog, whose criteria read "A confirmation or kept state whose subject is gone (host
  removed, listing emptied, account key changed) closes or is invalidated." R-HYK37 and R-3Q9K1 freeze the ids but do
  not keep the question open.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Also close the global question once none of its frozen checkouts is listed any more on hosts
  whose listing has settled. About 55 lines, tests included. Size gate: if the diff goes over about 100 lines (code,
  tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and
  brings the item back to the maintainer.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## trash-help-cuts-off-failure-sentence.md

- Outcome: `fix code`
- Assessment: Several hosts are freeing space at once and one checkout could not be deleted. The hover text of the Trash
  button lists the busy hosts first and is cut after eight lines, so the last sentence, that something could not be
  deleted, may be missing. Trash itself still shows it. Partly correct. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. listing.rs `help` puts the hosts first and the failure last, in one sentence. It is short help,
  drawn at most 280 px wide and cut at eight lines (layers/tooltip.rs:1019-1022, theme.rs:638-644). The order and the
  cut are confirmed. How many hosts it takes (the finding estimates 3 to 8, by name length) is not. Not verified: The
  text widths in the real font, so the number of hosts needed. Bucket: `other`. other is right.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Put the failure sentence first, or name at most two or three hosts and count the rest. About 12
  lines, tests included.
- Execution: planned in `plans/queue/trash-counts-and-warnings.md`

## voice-send-waits-forever-for-microphone.md

- Outcome: `fix code`
- Assessment: You dictate a prompt and press Send. The recording controls disappear while Farhelm waits for macOS to
  close the microphone. If macOS never finished, nothing would tell you, the voice shortcut would do nothing, and your
  words would not arrive until you switched sessions, which discards them. Unresolved. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. Confirmed in the source: voice/controller.rs `event` clears the deadline once
  listening starts, `stop` sets none for Send, `status` hides the controls, `active` turns off Escape and press_shortcut
  swallows the shortcut while a Send is out. The recorder reports the end only after AudioQueueStop and
  AudioQueueDispose return (farhelm-desktop/src/voice.rs, `Queue::close` and the end of `record`); its own five-second
  check runs before that. Not confirmed: that those calls can hang. The file only says that disposal may be slow. Not
  verified: Whether macOS can really block there without end. Only an observed hang or Apple's documentation would
  settle it. Bucket: `other`. other is right while the hang is not established; an observed one would make it highest,
  since dictated text could be lost.
- Decision: One question settled 25 findings: "Can these very rare cases stay as they are, although the result would
  matter?" The maintainer chose "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" on
  2026-12-24: Fixes the cases where Farhelm acts on a machine or service it didn't check, weakens an approval, leaves an
  agent running unseen, or loses your words or a control you need. Leaves lost notices after a double failure, very
  narrow moments, and what you accepted before. Retry on a failed sandbox deletion is among the 13; you called it
  harmless twice in November. For this finding that means `fix code`.
- Completion criteria: Start a short deadline when Send stops a listening microphone, and report it when it passes. Best
  done after keep-dictated-speech, which can then offer the kept recording. About 50 lines, tests included. Do this
  after the plan `keep-dictated-speech`, which changes the same code. (With `voice-blur-and-tab-switch-untested.md`.)
- Execution: planned in `plans/queue/voice-stops-and-sends.md`

## restart-with-keeps-recovery-card.md

- Outcome: `fix code`
- Assessment: A session was interrupted, and you restart it with changed settings. The restart works, but the card
  offering to recover the session stays until the next update, so it looks as if nothing happened. An ordinary restart
  clears it at once. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The only caller of
  `card::restart_finished` is session_list/restart.rs:528. The launcher's `settle` in launcher/launch.rs does nothing
  for a finished restart. The helm's `merged_status` (crates/farhelm-helm/src/session_cache.rs:146) keeps Interrupted
  over a provisional Unknown status, so the card stays until a real status arrives. R-BQP53 says only that success "can
  dismiss" the card. Not verified: The length of the delay; from reading, about one listing round trip. Bucket: `other`.
  `other` is right: it corrects itself shortly.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Call the same dismissal from the launcher when a Restart with succeeds, with a test. About 40
  lines, tests included.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## unavailable-card-claims-session-running.md

- Outcome: `fix code`
- Assessment: You open a session whose host cannot be reached. The card says the session is still running there and
  Farhelm will reconnect, even right under a line saying it exited, while you are deleting that sandbox, or after the
  sandbox is gone for good. You could wait for something that will never return. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. unavailable.rs, notice: the fallback sentence is used whenever
  phase::remedy returns none, which includes unreachable, connecting and a running deletion (phase.rs, remedy). notice
  gets no session status, although Notice::of has the row, and shows_row is just the stale flag, so ended sessions get
  it too. A standalone sandbox being deleted reaches it (farhelm-helm/src/hosts.rs, forget_host_locked), because
  environment_notice rewords only a session's own environment. For a missing sandbox the advice to delete the host is
  only in the small diagnostics (manager.rs:18631 test). The suspended and suspending sentences ('This session will
  continue') have the same blind spot. Not verified: Not seen on screen. Bucket: `other`. 'other' is defensible. It is
  the most visible item of this batch; 'high' would need users to act on the false reassurance.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say the session was running when last seen only if its last status was live, and otherwise say
  just that the host isn't responding. Give a running deletion its own sentence, and lift the missing-sandbox advice
  into the explanation if that is cheap. About 90 lines, tests included.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## deletion-failed-card-names-missing-retry.md

- Outcome: `fix code`
- Assessment: Deleting a session's sandbox or container failed. The card over the session says to choose Retry to try
  again, but the card has no such button and does not say that Retry is in Hosts. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. phase.rs, remedy, last arm: 'Choose Retry to try deleting it
  again.', written for the Hosts panel. unavailable.rs, notice uses it as the explanation, and environment_notice
  rewords only a deletion still running (failure: None). environment_ui.rs:1272-1288 already has 'Open Hosts to retry
  deleting it.' for both providers, and the header's disabled buttons use it (environment_tests.rs:293-303). Not
  verified: Not run. Bucket: `other`. 'other' is right: the attention list still leads to Hosts.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Use the existing failed-deletion sentence on this card, and add a test for the failed case. About
  20 lines, tests included.
- Execution: planned in `plans/queue/session-pane-cards-offer-help.md`

## held-interaction-signal-drop-untested.md

- Outcome: `fix code`
- Assessment: Farhelm holds back an alert when it sees you working in a session that waits for you, and it sends that
  signal at most every two seconds. A delayed signal must be dropped if the session stops waiting first. If that broke,
  a leftover signal could go out for a session that no longer needs you, and no test would notice. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. session_pane.rs, signal: the delayed send checks reads_waiting
  before sending. R-11XY6 names interaction_tests.rs::the_interaction_signal_is_throttled_but_not_lost, which keeps the
  session blocked throughout and changes only whether the window is active. No other test in that file covers it (read
  lines 90-215). Not verified: The voice tests that use the same delay were not read; the finding says they do not cover
  it. Bucket: `other`. 'other' is right: the code is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test: hold a signal back, make the session stop waiting, let the delay pass, and expect no
  send. About 25 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-sessions.md`

## ssh-destination-shown-behind-alias.md

- Outcome: `fix spec+code`
- Assessment: You give a host an alias so its address does not show around the app. When that host runs another Farhelm
  version or cannot be reached, the card over its sessions can still show the real address. An agent that acts on such a
  session can be told it too. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  farhelm-helm/src/manager.rs:7891-7911 (skew_remediation) builds its sentence from the destination and never looks at
  the alias. phase.rs passes it on verbatim and unavailable.rs makes it the card's main text. sessions.rs:884-905
  (refusal_text) puts the same sentence and the last connection error into refusals. For containers, ssh_failure_detail
  (manager.rs:7624-7656) writes the container host's destination itself. SSH's own error lines are passed through as
  well. The sign-in case is already protected, with a comment citing R-SD8RV (unavailable.rs, evidence closure). Not
  verified: The path from the refusal to an agent's reply (agent_requests.rs) was taken from the finding. Bucket:
  `other`. 'other' fits, since no rule treats the address as secret from agents. It would be 'highest' if the maintainer
  sees the alias as a privacy boundary, so ask that.
- Decision: One question settled 16 findings: "Should Farhelm close the remaining gaps where something of yours is lost,
  exposed, left running or left billing?" The maintainer chose "Close them all, and remember which key each sandbox
  belongs to" on 2026-12-24: “Not found” counts as deleted only under a key that is known to reach the sandbox, build or
  snapshot. Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and
  asks first. If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money. The size is a rough guess. For this finding that means `fix spec+code`. Rules to change: R-SD8RV.
- Completion criteria: Name the host by its display name in the version-mismatch sentence and in the container-host
  sentences. Decide separately whether to accept SSH's own words or to carry a second, address-free text as sign-in
  does. About 70 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## parked-session-waits-out-reconnect.md

- Outcome: `fix code`
- Assessment: You send a message in the Farhelm interface and switch to another session. The host drops away for a while
  and comes back. When you return, the first session can say it is reconnecting for up to 30 seconds, although the host
  is already connected, and your message waits with it. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. session_pane.rs, sync ('The host answering again ends every reconnect wait') nudges only the mounted
  session, and only if it was seen unreachable; Mounted::new starts with stale: false, and prune_parked only drops sets.
  The wait grows to 30 seconds after the retries (farhelm-helm-client/src/reconnect.rs:71-81).
  DirectAgentView::reconnect_now (view.rs:2734) is not called by anything else automatic for a parked view. Reconnect
  now ends the wait by hand. Not verified: Not run. That no other caller nudges a parked view rests partly on the
  finding's search. Bucket: `other`. 'other' is right: it heals itself within 30 seconds.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Nudge a kept view when it is shown again on a reachable host. The fuller shape also watches each
  hidden session's host, so the message goes out without a return. About 50 lines, tests included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## unavailable-card-tests-skip-host-states.md

- Outcome: `fix code`
- Assessment: When a host is out of reach, a card explains why and what to do. The tests meant to hold those words leave
  out several causes, such as a changed host identity, a host managed by another Farhelm, and one being deleted. Wrong
  advice there could ship unnoticed, and one wrong sentence already has. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. unavailable_tests.rs, the_cards_words_name_the_cause_the_remedy_and_the_evidence
  (from 998) covers unreachable, local, connecting (diagnostics only), version mismatch and duplicate (diagnostics
  ignored), connected, suspended, suspending (explanation only) and stopped. It has no identity mismatch, owned
  elsewhere, identity unverified, retired or deleting case, and a search of the file finds no deleting state.
  Correction: sign-in needed has its own test (sign_in_uses_the_completed_attempt_or_only_the_known_phase). Not
  verified: Whether environment_tests.rs covers some of these through the drawn card; the hits there are about hover
  help on a failed deletion. Bucket: `other`. 'other' is right: test only. Goes with
  unavailable-card-claims-session-running.md and deletion-failed-card-names-missing-retry.md.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a table of the missing host states that asserts heading, explanation and diagnostics, in the
  same change as the card's wording fixes. About 80 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-sessions.md`

## late-tab-closed-by-open-delete-question.md

- Outcome: `fix spec`
- Assessment: You press New terminal on a slow host, it is reported as failed, and you choose Delete on that session,
  which has another tab open. If the new shell opens after all while the question is up, it is closed too, although the
  question didn't mention it. You could not have typed anything into it. Partly correct. Checked on main (`230cbcdb1`)
  by reading the code, not reproduced. delete.rs:166-190 and 358-385: a question that named tabs sends the Delete with
  no tab check. That is what R-7KJS4 states: 'a tab opened after such a prompt was shown is closed without its own
  consent', headed 'Accepted gap', with no reason. The finding's own analysis of the single route (a New terminal the
  helm answered with a timeout while the host carried on) is taken from its text. A second desktop app on the same helm,
  raised as another route, displaces the first window, which goes inert. Not verified: The helm's timeout path was not
  re-read. Bucket: `other`. `other` is right: what ends is a shell nobody could have used.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-7KJS4.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add one
  sentence to R-7KJS4 giving the reason for the after-the-question case too: the user cannot type into a tab while the
  question holds the keyboard. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## switch-save-test-covers-six-of-eighteen.md

- Outcome: `fix code`
- Assessment: A future change could make one Settings switch save a different setting, and no test would notice. You
  would turn one thing on and find another changed. Every switch saves the right setting today. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. The table at settings/tests.rs:2165 has 6 entries; Choice::ALL
  has 18 (settings/choices.rs:196-215). The mapping in choices.rs:243-292 is right for all 18. Correction: some of the
  other 12 are tested elsewhere (Codex about tests.rs:4047, Grok about 3839). Muse, Antigravity trust and the
  Antigravity hook have no save test. The read test (about tests.rs:2413-2440) sets all six dismissals together, so it
  would not notice two of them swapped. Bucket: `other`. `other` fits: a test gap over code that is right today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Make the save test's table cover every choice, and set one dismissal at a time in the read test.
  A smaller shape adds only the three switches with no save test. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## unsaved-setting-rules-disagree.md

- Outcome: `fix spec`
- Assessment: Nothing goes wrong in the app today. The rules say in one place that only two settings may show a new
  value before it is saved, while many switches do so on purpose, and in another place describe undoing a choice that
  had already taken effect everywhere. Someone changing Settings later could make an unsaved choice take effect.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-51HMW ('No other view keeps such a
  copy'), R-898GY ('two exceptions') and R-H800G name only the sidebar width and terminal text size, as does R-Z9VG6.
  session_list/queued_preference.rs module docs say the list's order, Compact and the rail's expansion show a queued or
  in-flight choice first, and R-KBJZH says a group's collapse does the same. settings/tests.rs:2244-2260 pins that a
  switch shows its pending value during a save. On the other side R-MX3GK ('Mounted terminals and later actions cannot
  keep using a failed save') and R-P8E54 presuppose an unsaved value in use elsewhere, which R-8WHZV denies for trust
  hints. R-MX3GK now also lists the voice shortcut and microphone choice. Not verified: Whether the newer voice shortcut
  and microphone choices really apply app-wide before they are saved; R-MX3GK must keep that part if they do. Bucket:
  `other`. `other` is right: no effect on users today.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-51HMW, R-H800G, R-898GY, R-Z9VG6, R-MX3GK, R-P8E54.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State one
  principle in R-H800G, R-51HMW and R-898GY: a control may show its own pending choice until the save's reply, and an
  unsaved choice never applies outside that control. Then align R-Z9VG6, R-MX3GK and R-P8E54 with it. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## settings-footer-claims-switches-save.md

- Outcome: `fix code`
- Assessment: On the Notifications page of Settings, the footer says switches save right away. The sound switches do,
  but the ones for ntfy alerts, blocked agents and quiet hours look the same and wait for Save. The footer corrects
  itself once you flip one, and closing asks about unsaved changes. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. settings.rs, FOOTER_NOTE: 'Switches save right away. Form changes wait for Save.', drawn on
  every page without unsaved changes except custom agents, which are left out for this same reason (about 2193-2195).
  The Notifications page draws the immediate switches and the ntfy form together (section body, about 1960). R-8BSR6
  makes the latter one form with one Save. The words 'Form changes wait for Save' hint at it without saying which
  switches belong to a form. Not verified: That the form's switches look identical was taken from the finding (ntfy.rs).
  Bucket: `other`. 'other' is right: the choice is never lost silently.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Reword the note, for example 'Switches outside a form save right away. Form changes wait for
  Save.', or give Notifications its own note. About 10 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## discard-keeps-failed-save-error.md

- Outcome: `fix code`
- Assessment: A Settings save is refused, so you press Discard. The field goes back to the saved value, but the error
  about the text you threw away stays under it. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. settings/file_types.rs, discard (about :206-210), and settings/voice.rs, discard, clear only the local
  validation error; the helm's refusal is cleared only when the next save starts (voice.rs:493 draws it). The voice
  form's comment says 'Discard also retires any diagnosis of the abandoned text.' The notification and key forms do
  clear it. Checkout fields must keep their reason (R-8YPQ2), so the fix should not be made in the shared draft for
  everyone. Bucket: `other`. other is right: stale text only.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Give these two forms a user Discard that also clears the refusal and the 'busy' line. About 45
  lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## close-rule-omits-recipe-delete-exception.md

- Outcome: `fix spec`
- Assessment: One written rule says closing Settings waits for a recipe being deleted; another says it doesn't, which is
  what the app does. A reader who trusts the first could make Settings hang open until a deletion ends. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/INTERNALS.md:60 (R-4EZSC) lists 'editor
  Delete' among what a close waits for. R-NR1D5 says 'Recipe builds and deletes, leftover cleanup and Create SSH key
  carry on by themselves and do not hold it.' settings/editing.rs:366-376 and the test
  recipe_leave_tests.rs::a_close_while_the_delete_is_out_closes_at_once follow R-NR1D5. A credential's deletion does
  hold the close. Bucket: `other`. other is right: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-4EZSC.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in the
  internal rule that a recipe's deletion is the exception. Pairs with close-during-recipe-delete-drops-edits.md. No code
  change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## refused-page-save-steals-page-and-focus.md

- Outcome: `fix code`
- Assessment: You save a Settings page, then move on to another page or start searching. If the save is then refused,
  Settings jumps back to the first page, clears your search and takes the keyboard away from what you were typing in.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/editing.rs, edit_finished
  (:909-935), reveals the failure by clearing the search and showing the section without asking whether the user has
  moved on. close_settled in the same file does ask. R-V4P1S: 'Once the user has moved on, a later result moves no
  focus…The result shows up where it belongs'. Not verified: Which control ends up with the keyboard, and whether a key
  typed at that moment could flip a switch that saves at once. Bucket: `other`. other is right: interrupted typing, and
  the refused edit is kept.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: Note the press that started a page's save and don't jump when the user has done something since.
  The error stays on its page; optionally mark that page in the list. About 70 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## checkouts-page-claims-live-updates.md

- Outcome: `fix code`
- Assessment: A label on the Checkouts settings page says changes made from the command line or by an agent show up
  right away. They don't: the page keeps showing the values it read when it opened. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. settings/frame.rs has_live_choices (about :171) includes Checkouts,
  with the tooltip 'Changes from the command line or an agent show here right away.' (about :470). settings/checkouts.rs
  says of its values 'which the helm does not push', and the command line writes them straight to the store (helm
  checkout_config.rs, about :1745). A save over a changed value is refused, not silently overwritten (R-C4076). Bucket:
  `other`. other is right: a stale save is refused, so nothing is overwritten.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Drop the label from that page. Larger shape: read the values again when the page is shown. About
  15 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## discard-not-withdrawn-from-close-save.md

- Outcome: `fix code`
- Assessment: You choose to save everything while closing Settings, then press Discard on one page before its turn
  comes. Closing can stop there without a reason, or, for the file types page, store the default list as if you had
  chosen it. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. components'
  DraftInput::discard (drafts.rs:317-320) marks the draft untouched but does not count as an edit, and advance_loop in
  settings/editing.rs only checks the approved revision. The checkout field and the key form then refuse to save, which
  ends the loop with no error. The file types form has no such check and would save the default text explicitly. Bucket:
  `other`. other is right: the stored value is the default and nothing typed is lost against the user's wish.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix code`.
- Completion criteria: Skip a form with nothing left to save when its turn comes, or count a discard as an edit that
  withdraws the approval. About 50 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## discard-revives-saved-line.md

- Outcome: `fix code`
- Assessment: You save a setting, start another edit and then discard it. The word Saved appears again, as if the text
  you just threw away had been saved. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The
  line is shown when a save has succeeded and the field is not being edited: settings/ntfy.rs (about :1390),
  file_types.rs (about :339) and checkout_field.rs (about :687). None of the three discards (ntfy.rs:867,
  file_types.rs:206, checkout_field.rs:432) clears that mark. Bucket: `other`. other is right: misleading text, the
  stored value is correct.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Clear the saved mark in each form's Discard. About 45 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## ntfy-lock-tests-click-hidden-switch.md

- Outcome: `fix code`
- Assessment: Two tests check that the phone-notification form cannot change while it is saving or sending a test. If
  their click lands off screen, they would pass even if the form could be edited, and a later mistake there could go
  unnoticed. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  nothing_edits_the_form_while_its_save_is_in_flight (settings/tests.rs:6291) and
  send_test_sends_nothing_of_the_form_and_reports_how_it_went (6534, click about 6579) click the switch without first
  scrolling it into view. The helper into_view (5672) warns about exactly this, and other clicks in the file use it. Not
  verified: Whether the switch really is outside the visible page at those clicks; only running the tests can show that.
  Bucket: `other`. `other` fits: test only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Scroll the switch into view before both clicks. About 4 lines, tests included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## credential-delete-says-saving.md

- Outcome: `fix code`
- Assessment: You delete a saved credential in Settings. While Farhelm works, the line above the buttons says it is
  saving, which is the opposite of what you asked for. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. settings/credentials/editor.rs, footer() (about :411), shows one fixed 'Saving…' line and accessible name
  whenever busy() holds, and busy() is saving or deleting. The deletion is normally short, so it is a brief flash. Not
  verified: How long the line is visible in practice. Bucket: `other`. other is right: brief wrong wording.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say 'Deleting…' while the deletion is out. About 12 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## undelivered-credential-wording-drift.md

- Outcome: `fix spec`
- Assessment: When a saved credential can't reach a host, Settings now says it was saved but couldn't be delivered to
  that host. The written rules still quote an earlier sentence, so someone following them could 'correct' the app back
  to the old words. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  settings/credentials.rs:658 draws "Saved, but couldn't deliver to ". CONTRACT/environments-recipes.md:63 and :389
  (R-GS2BM) quote "Saved; not delivered to <host>: <reason>". The docstring at credential_tests.rs:974 has the old
  words, while the assertions at :1021 and :1329 have the new ones. Bucket: `other`. other is right: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-GS2BM.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Put the
  current sentence in the rule's summary and detail, and in the one test docstring. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## container-delete-drops-keyboard-focus.md

- Outcome: `fix code`
- Assessment: You use the keyboard to delete a leftover container in Settings. After you confirm, the button you came
  from is unavailable while the deletion runs, so the keyboard position can jump elsewhere in the dialog instead of
  staying on that row. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. GUI
  settings/containers.rs:457 and :496 draw Delete and Refresh with .disabled(self.deleting). The sibling list,
  settings/tensorlake_sandboxes.rs, uses .busy(self.deleting) and says why. components/button.rs (about :1138) keeps a
  busy button focusable and a disabled one not. prompt.rs:963-989 returns focus to the control that opened the question.
  Not verified: Which control receives the keyboard position afterwards; that needs a run. Bucket: `other`. other is
  right: a keyboard annoyance, nothing lost.
- Decision: One question settled 20 findings: "Should everything work with only the keyboard, and be read out by a
  screen reader?" The maintainer chose "Fix them all" on 2026-12-24: Includes telling screen readers which controls are
  unavailable, everywhere (about 120 lines and an addition to the interface toolkit). For this finding that means
  `fix code`.
- Completion criteria: Draw Delete and Refresh as busy instead of disabled while the deletion runs, as the sandbox list
  already does, with a test. About 25 lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## close-during-recipe-delete-drops-edits.md

- Outcome: `fix spec`
- Assessment: You edit a recipe, decide to delete it, and close Settings while the deletion runs. Settings closes
  without asking about the edits. If the deletion then fails, the recipe is still there but your unsaved edits are gone.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/recipes/editor/leaving.rs:105
  asks only when nothing is being deleted. It is deliberate: a comment in editor.rs says 'A pending delete has already
  made the user's intention about this draft explicit.', the test a_close_while_the_delete_is_out_closes_at_once pins
  it, and the parity notes say 'Here Settings closes without asking: the recipe is going…'. R-NS0X3 and R-H6N07 have no
  such exception, and R-NR1D5 speaks only of waiting. Bucket: `other`. other fits: only form edits to a recipe the user
  chose to delete are at risk.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-NS0X3, R-H6N07.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State the
  exception in the two rules, with its reason: the user has just agreed to delete the whole recipe. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## container-recipe-told-to-rebuild-snapshot.md

- Outcome: `fix code`
- Assessment: You change a sandbox recipe to a base that only works in containers. Settings tells you to rebuild its old
  snapshot to apply the change, but there is no way to do that, and another line says that base isn't supported.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/recipes.rs, snapshot_status
  (about :347-364), writes 'Base changed since this snapshot was built; rebuild it to apply the change' and the same for
  packages without looking at whether the base can be built. The line for an unsupported base (about :421) offers no
  action. R-8T4SM keeps the old snapshot, and R-1Q83D asks for the warning, not for the instruction. Bucket: `other`.
  other is right: confusing words only.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Leave out the 'rebuild it' half when the recipe's base can't be built as a snapshot. About 30
  lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## recipe-line-hides-running-preparation.md

- Outcome: `fix code`
- Assessment: You press Rebuild on a container recipe because its image is over a day old. The line keeps saying it is
  outdated and will be prepared at the next launch, or repeats the last failure, instead of saying that it is being
  prepared now. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/recipes/places.rs
  (about :331) shows a reason before it looks at whether a preparation runs, and launcher/view/placement.rs (about :265)
  has the same order. The helm sends the reason whether or not a job runs (environment/build.rs, place_view: failure or
  freshness). R-7Y32C asks for the build status. The step's name is shown in Settings and Rebuild is unavailable
  meanwhile, so there is a hint. An image counts as outdated after 24 hours, which makes this common for container
  recipes. Bucket: `other`. other is acceptable as nothing is lost; high is arguable because it is common.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Show the running preparation first in both places, or have the helm leave the reason out while a
  job runs. About 70 lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## recipe-editor-misses-new-credential.md

- Outcome: `fix code`
- Assessment: While editing a recipe you go to the Credentials page to add the token it needs, as the recipe page
  suggests. Back in the recipe the new token isn't in the list until you leave the recipe and open it again. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/recipes/editor.rs:381 reads the
  credentials once when the editor opens. settings.rs, show(), rereads on entering Credentials but not on entering
  Recipes. The help text sends the user to Settings → Credentials. Catalog::read keeps names already chosen, so a reread
  is safe for the draft. Bucket: `other`. other is defensible because reopening the recipe works; high is arguable, as
  the workaround means saving or giving up the draft first.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Read the credentials again when the Recipes page is shown with an editor open. About 50 lines,
  tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## leftover-cleanup-message-never-clears.md

- Outcome: `fix code`
- Assessment: You delete a leftover container or sandbox and Farhelm says the cleanup is taking long or failed. You
  press Refresh, the item has gone from the list, but the old message is still there, so you can't tell whether
  something is still wrong. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  settings/containers.rs clears its failure only when a new Delete question is asked (:299), not when a round of reading
  starts or answers. settings/tensorlake_sandboxes.rs clears its delete failure only on a new question or a changed key,
  not on refresh or answer (:252, :285). The helm's own message (podman.rs:1265) sends the user to the list to see
  whether the container is gone. The finding holds for both lists. Bucket: `other`. other is right: misleading text that
  goes when Settings is reopened.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Remember which item the message is about and drop it once a later successful read no longer lists
  that item. Simpler shape: drop it whenever the user presses Refresh. About 80 lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## older-listing-revives-deleted-container.md

- Outcome: `fix code`
- Assessment: You delete a leftover container while its list is still loading. The slower, older list arrives last and
  shows the container again, although it is gone. Refreshing corrects it. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. settings/containers.rs:265-287 accepts any listing whose round matches; delete()
  (:339-380) rereads with the same round, so a read started before the deletion is still accepted after the newer one.
  Delete is not held back while a read is out. A comment there says a container this section just deleted must stay
  gone. A listing may take up to 20 seconds (R-TV9YX). Bucket: `other`. other is right: a wrong row, nothing lost.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Start a new round for the read after a deletion so older answers are ignored. Take care that
  pending host-check refusals of the old round are not dropped with it. About 35 lines, tests included.
- Execution: planned in `plans/queue/recipes-and-containers-settings.md`

## key-conflict-message-outlives-conflict.md

- Outcome: `fix code`
- Assessment: You typed different new Tensorlake keys on two Settings pages, and closing Settings asks you to pick one.
  If you do so by emptying or correcting one of the fields, the red message stays although nothing conflicts any more.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings.rs draws the message whenever
  key_conflict is set (Credentials section, about 1985). editing.rs clears it only in discard_page, at the start of a
  save loop, and settings.rs on an import. Editing either field does not. keys_disagree (editing.rs, about 987) can
  answer the question at any time. Refinement: a Save, or a Discard on any page, does clear it. Not verified: The form's
  own Clear was not read. Bucket: `other`. 'other' is right: misleading text; no key is chosen for the user.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Draw the message only while the two typed keys still differ, and extend the existing close test.
  About 15 lines, tests included.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## key-form-keeps-outcome-of-replaced-key.md

- Outcome: `fix code`
- Assessment: You test your Tensorlake key in Settings and see the result. The key is then replaced from the other place
  that edits it, and the first form still shows the old key's result as if it were about the new one. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. settings/tensorlake_key.rs, outcome(), compares only the
  form's own typed text. Its watcher on the account updates the placeholder and nothing else. The account already counts
  saved keys (key_saved, :216), and the sandbox list uses that count to drop its own state. Bucket: `other`. other is
  right: a stale result, no key is exposed or lost. What settles it: 2026-11-24 decision "Close or invalidate them",
  with the completion criterion 'A confirmation or kept state whose subject is gone (host removed, listing emptied,
  account key changed) closes or is invalidated.' R-6Z0H7 forbids only sharing an outcome between the forms.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Remember the count of saved keys with each result and hide the result when it changes. A form's
  own save must record the count after its own change. About 45 lines, tests included. Size gate: if the diff goes over
  about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog
  fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/settings-pages-keep-edits.md`

## unreadable-ssh-key-test-missing-case.md

- Outcome: `fix code`
- Assessment: If Farhelm can't read the SSH key that sandboxes need, the recipe page should refuse to build and say why.
  A test claims to check that but checks only a missing key, so a mistake in this case on that page could go unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. settings/recipe_tests.rs, about
  :1123-1145: the docstring says 'an unreadable key does the same with its reason', but only the not-created case is set
  up. The launcher's test recipe_build_tests.rs:540, an_unreadable_keys_reason_is_drawn_as_host_text, covers the shared
  check both screens use, so only this page's drawing of it is untested. Bucket: `other`. other is right: the shared
  check is tested elsewhere.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the second case to the test, or drop the claim from its docstring. About 20 lines, tests
  included.
- Execution: planned in `plans/queue/tests-gui-hosts-and-settings.md`

## held-shortcut-tests-bind-own-chords.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. If a change broke the Delete or Rename shortcut while you are in a terminal, two
  tests that claim to prove it works would still pass, though other tests would catch a changed key. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. actions_tests.rs `bind_session_shortcuts` (about 324) binds
  the literal chords to DeleteSession, RenameSession and QuickSwitcher on top of the installed keymap, and its doc still
  says "as the session list will". The doc of `session_shortcuts` claims that a wrongly changed chord fails these tests,
  which is false. As the finding says, shortcuts/tests.rs checks the installed chord for each action in the app's root
  context, so what is unproven is only the installed binding from a focused terminal. Not verified: The mutation
  (removing the installed binding) was not run. Bucket: `other`. `other` is right; no effect on users.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Delete the helper's binding step so that the tests press the chords the app installs, and correct
  its doc. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## helm-crash-alert-says-cannot-start.md

- Outcome: `fix code`
- Assessment: You are working in Farhelm and an internal part crashes. The app closes with a message saying it cannot
  start, although it had been running, and does not tell you that your sessions carry on and that you can open it again.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-desktop/src/lib.rs about
  746-772: the thread watching the embedded helm calls refuse_and_exit, whose title is fixed as
  `farhelm-desktop cannot start` (about 1824). `helm_ended()` is called only from
  crates/helm-client/src/channel/tests.rs:569, so the test cited by R-K4T2F covers a path the app does not use. The code
  comment accepts showing an alert and exiting, not that title. Not verified: No known defect causes this crash, so I
  could not judge how often it happens. Bucket: `other`. `other` is right: very rare, and only the wording is wrong.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Give this case its own title and text, for example that Farhelm stopped unexpectedly, that
  sessions are still running, and to open it again. About 30 lines, tests included.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## notices-window-not-keyboard-scrollable.md

- Outcome: `fix code`
- Assessment: You open Open-Source Notices without using a mouse. You see the first screen of a very long text, and no
  key scrolls it any further. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  desktop/licenses.rs `content` draws a plain list in a region with a name and a role but no focus, tab stop, scroll
  state or key handling, and `NoticesView` adds none. The app has a shared scroll stop for this (components/mod.rs:713
  `scroll_stop`). R-NHE74, the window's own rule, states no exception, and R-W4PPP's exceptions don't include it. Not
  verified: Not run. Whether the shared scroll stop works with this kind of list as it is, or needs a small adapter.
  Bucket: `other`. `other` is right; the window is rarely opened and the same text can be printed from the command line.
  What settles it: R-W4PPP (CONTRACT/keyboard-focus.md): "Every scrollable region can be reached and scrolled by
  keyboard alone on every platform the desktop app ships on". R-A06TZ: "A scrollable region whose content holds nothing
  focusable gets its own tab stop with an accessible name." R-R42A3: where the UI differs, it is "a known drift to fix
  toward the rule, never a reason to change the rule."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Give the list the app's shared scroll stop, focused when the window opens, with a test that Page
  Down and End move the text. About 60 lines, tests included. Size gate: if the diff goes over about 100 lines (code,
  tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and
  brings the item back to the maintainer.
- Execution: planned in `plans/queue/screen-readers-reach-controls.md`

## update-results-not-announced.md

- Outcome: `fix code`
- Assessment: You use a screen reader in the Mac app and choose to check for updates. Nothing is spoken: not that it is
  checking or installing, not that you are up to date, not that the check failed or that an update is ready. You have to
  go back to the version number to find out. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. update_readout/view.rs `status` returns nothing while idle, so no region stays mounted, and its element is
  a StatusMark that sets only a role and a label (components/status_mark.rs:105-126), no live priority. The
  accessibility libraries announce only nodes with live set (accesskit_consumer 0.38.0 node.rs:889-893, accesskit_macos
  0.26.3 event.rs:236 and 299). In the app only trust_band.rs:447 and launcher/view/checkout.rs:1037 set it.
  announce_update_ready (update_readout.rs:169) has no caller outside tests, and a comment at update_readout.rs:105
  wrongly says the words are announced. Not verified: The silence was not observed with VoiceOver. Bucket: `other`.
  other is right: the result stays readable on the control. The size is near the 100-line gate. What settles it: R-CN3TN
  (CONTRACT/app-updates.md): "Inline update progress and outcomes are announced to screen readers". R-2F4JF: "The inline
  status is a persistently mounted polite live region beside either version rendering". R-6JCBQ: "Successful readiness
  has hidden \"Update ready\" words in the live region". view.rs:27-29 and
  docs/gpui/parity/desktop-integration-and-linux-packaging.md call it "a known gap", that is not yet built, not a
  decision against it, and no rule states the gap.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Keep a polite live label mounted beside the version, holding the status words or the hidden
  "Update ready" words as its value, renewed per request. Test the live property and correct the two comments and the
  parity note. About 95 lines, tests included. Size gate: if the diff goes over about 100 lines (code, tests and docs,
  not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the item
  back to the maintainer.
- Execution: planned in `plans/queue/app-updates-keep-choices.md`

## version-hover-tests-check-unused-function.md

- Outcome: `fix code`
- Assessment: Nothing is wrong for users today. The tests meant to guard what you read when you hover Farhelm's version
  number check a leftover from the old app instead. A wrong text for a release candidate, or one that promises updates
  where none run, could ship unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. A
  search finds version_tooltip (update_readout.rs:287) used only by its own file's tests. The app uses version_help
  (sidebar/header.rs:136) and the updater's readout through idle_tooltip, as R-YCZ4C says. R-VA304 and R-WE2S2 cite
  a_window_without_an_updater_names_its_build_without_update_advice, and R-VCW6N cites
  an_updater_readout_supplies_the_release_windows_hover; both go through the unused function, though the latter still
  pins idle_tooltip's words. The mismatch test describes a state R-43VDK rules out. sidebar/tests.rs:207-212 checks
  version_help for one development and one release version. Bucket: `other`. other is right: no product fault.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Delete the unused function and its mismatch test, point the remaining cases at the functions the
  app uses, and correct the three citations. About 90 lines, tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## linux-title-bar-missing-from-spec.md

- Outcome: `fix spec`
- Assessment: On GNOME, Farhelm draws its own title bar so that you can move, maximize and close the window. The rules
  never mention it, and one says the Linux window gets no dragging. Someone following them could remove it and leave you
  with a window you can't move with the mouse. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. R-ZF97Y: "The Linux window layout keeps its existing appearance and gains no title-band drag or zoom
  behavior." desktop/linux_title_bar.rs:1-31 describes the drawn bar as "recorded as a deviation from R-ZF97Y" and says
  when it was settled (2026-11-13 and 2026-11-14, with the migration's coordinator). The record is in
  docs/gpui/parity/desktop-integration-and-linux-packaging.md. In the spec files only the scope line of
  desktop/CONTRACT.md mentions a title bar. TODO.md lists untested behavior of the bar on real GNOME and KDE, not the
  missing rule. Not verified: Whether the maintainer personally approved the bar; the code says the coordinator settled
  it. Bucket: `other`. `other` is right; the shipped behavior is the intended one.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-ZF97Y.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add a rule
  for the drawn bar: when it shows, its three buttons, dragging and double-clicking, and that it leaves focus alone.
  Limit R-ZF97Y to the app's own rows, citing the existing tests. The smaller shape is one exception sentence in
  R-ZF97Y. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## harness-marks-ship-without-licenses.md

- Outcome: `fix code`
- Assessment: Farhelm shows small logos of some agents, drawn from projects whose license asks that its notice go with
  every copy. The notices window in the app does not include them, so nothing breaks for you, but Farhelm does not meet
  those license terms. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-desktop/src/lib.rs:140-147, licenses_text, does not include THIRD_PARTY_NOTICES.md. The marks are
  compiled in at crates/gui/farhelm-gui/src/marks.rs:207, 219 and 225-226, and their MIT texts
  (`shall be included in all copies`) are in THIRD_PARTY_NOTICES.md:79, 101 and 125. A search of dependencies.txt and
  the ported-code notices for zechner, opencode and muse found nothing. docs/harness-marks.md:202 asks only for the
  THIRD_PARTY_NOTICES.md entry. Not verified: Whether the release archives carry THIRD_PARTY_NOTICES.md beside the app;
  I judged the app's own notices window. Whether so small a drawing needs the notice is a legal question. Bucket:
  `other`. `other` is acceptable; `high` is arguable only for the license side. Not `highest`.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix code`.
- Completion criteria: Add the marks' MIT notices to the text of the notices window, with a test that they are there and
  a step in the marks guide. Optionally widen R-973H7 to artwork. About 90 lines, tests included.
- Execution: planned in `plans/queue/app-starts-and-explains.md`

## whats-new-over-typing-untested.md

- Outcome: `fix code`
- Assessment: After an update, Farhelm shows what is new, but not if you have already started working. If a change broke
  that, the window could pop up over your typing and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. late_answer_after_prompt (whats_new/tests.rs, about 256) presses nothing and asserts
  that the user has not moved on. The check is wired from welcome.rs:209 and :217 through whats_new.rs:33 and :82.
  a_layer_does_not_open_once_the_user_moved_on covers only the general refusal, not this window's use of it. R-8863Y
  promises "If the user starts working ... the app does not show the dialog over it". Paths under
  crates/gui/farhelm-gui/src/. Bucket: `other`. `other` is right: a missing test over code that reads as correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a variant of the late-answer test that types first and expects no window. About 30 lines,
  tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## announcement-wait-rules-contradict.md

- Outcome: `fix spec`
- Assessment: Nothing is wrong for users as far as anyone found. One rule says that an announcement that is ready while
  another dialog is open waits for that dialog to close. Another says that it waits for the next start. A reader would
  not know which one Farhelm promises; it does the second. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. R-QKS1Y: a ready batch behind another modal "waits for that modal to close", enforced by review only.
  R-6MZVY: a refused batch "stays pending for a later window start or reset". welcome.rs StartDialogs::decide runs once
  per connection (sets `decided` first) and nothing retries when a dialog closes. The check runs before anything else
  can open, since a reset closes every layer and the decision is deferred only to the end of the same update. Not
  verified: That no other dialog can be open at that moment is from reading. Bucket: `other`. other is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-QKS1Y.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Remove
  R-QKS1Y, or reword it to what R-6MZVY says. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## feedback-failure-claims-nothing-sent.md

- Outcome: `fix code`
- Assessment: If sending feedback times out, the dialog says "Nothing was sent". The feedback may in fact have arrived,
  so trying again can send it twice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/feedback.rs:817 shows "Nothing was sent" for every failed phase.
  crates/farhelm-helm/src/feedback.rs:41 bounds the whole send, and :100-130 reports a timeout or a lost connection as a
  failure, although the service may already have accepted the message. The test in
  crates/gui/farhelm-gui/src/feedback/tests.rs:436 pins the wording. R-37910 accepts a duplicate on retry, not the
  untrue sentence; R-MQZ1J asks only that the dialog say sending failed. Not verified: Not run. I did not check how the
  website's feedback service reports a failure after it stored the message. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Drop the note or reword it to "Sending failed", for every failure. Alternative: keep "Nothing was
  sent" only for failures known to happen before the send. About 15 lines, tests included.
- Execution: planned in `plans/queue/menus-and-help-stay-clear.md`

## refused-shortcut-tests-check-wrong-field.md

- Outcome: `fix code`
- Assessment: When a quick-launch template cannot be used, New session should open unchanged. The tests look at the
  folder, which their template never sets, so a mistake that let the refused template change your other choices could go
  unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  templates/dispatch_tests.rs:561-574, about 1345-1375 and about 2406-2427 assert on the folder. The template they use
  (`nowhere`, about 213) sets a host and a command, never a folder. Bucket: `other`. `other` fits: test only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert on what the template does set, or give the template a folder. About 15 lines, tests
  included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## second-shortcut-press-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: Pressing a quick-launch key again while the first press is still being worked on should do nothing. The
  test for this would pass even if the second press were accepted, so a later mistake that starts things twice could go
  unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. templates/dispatch_tests.rs
  about 1110-1140 asserts only that no dialog is open before the catalog read is answered, which is true either way. The
  guards themselves are right (dispatch.rs about 400, launcher/view.rs about 365). Bucket: `other`. `other` fits: test
  only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert that only one catalog read was sent after the second press. About 8 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## launch-sends-template-applied-after-frame.md

- Outcome: `fix code`
- Assessment: You press a template's shortcut while the launcher is still loading templates, then press Launch. If the
  templates arrive just before your press, the session starts with the template's settings although the window still
  showed the old ones. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher/view.rs:511 applies the waiting template batches when the catalog read answers. apply_now (1189) raises the
  shown-template count at 1223 only for Replace with and Restart with, and 1547 compares that count. The footer press
  passes default consent, and submit builds from the live draft; only the default-folder and custom-chip checks look at
  the frame. New and Clone therefore have no check for a batch that landed after the last frame. Not verified: Not
  reproduced; the window between the answer and the next frame is well under a second. Bucket: `other`. `other` fits: a
  narrow race the rules already allow for ordinary launches.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Count applied template batches in every launcher mode and ignore a Launch press whose frame had
  not shown the current count. About 50 lines, tests included.
- Execution: planned in `plans/queue/launch-answers-tell-the-truth.md`

## wrapper-refusal-test-matches-field-label.md

- Outcome: `fix code`
- Assessment: When a template's command prefix is invalid, the editor should say why. The test looks for words that are
  on screen anyway as the field's label, so the explanation could turn wrong or useless and nobody would notice.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  a_wrapper_prefix_that_does_not_parse_refuses_save (templates/editor_tests.rs:2338) checks at 2357 that the screen
  contains "Wrapper prefix", which is the label of the field it just added. Line 2356 does check that a status line is
  drawn, so only the words are untested. The lines have moved since the finding. Bucket: `other`. `other` fits: test
  only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Check the status line's own words. About 5 lines, tests included.
- Execution: planned in `plans/queue/tests-launcher-and-templates.md`

## tab-switch-sends-no-focus-report.md

- Outcome: `fix code`
- Assessment: You switch from the agent's terminal to a shell tab. The agent still believes you are looking at it, so
  one that behaves differently when unwatched, for example by sending a notification only then, may stay quiet.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. tab_hidden in
  crates/gui/farhelm-gui/src/terminal/attached.rs:1743-1751 touches neither window_focus nor report_focus. Focus is
  worked out only while this terminal draws or when the window's activation changes, and a hidden tab is not drawn;
  set.rs show_tab (1489-1502) and choose send nothing either. The module docs (attached.rs:219-220) say hiding reports
  the loss; no spec rule was found that says so. Not verified: Clicking a tab may draw one unfocused frame first, which
  would send the report by accident. Which agents act on the report was not checked. Bucket: `other`. Other fits: the
  effect is a wrong hint to the agent, not a failure.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: In tab_hidden, record focus as lost and send the focus-lost report, with a test. Combine with
  scrollbar-stuck-after-tab-switch.md. About 40 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## scrollbar-stuck-after-tab-switch.md

- Outcome: `fix code`
- Assessment: You switch tabs with the keyboard while the mouse rests over a terminal, move the mouse away, then come
  back. The scrollbar is still showing although the mouse is elsewhere, until you move the mouse over the terminal and
  off it again. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. scrollbar_shown
  (crates/gui/farhelm-gui/src/terminal/attached.rs ~1548) uses pointer_over, which is set only in the hover listener
  (~2554). tab_hidden (1743-1751) does not reset it, and GPUI's hover listener reports only changes
  (vendor/gpui/src/elements/div.rs:3302-3345). Not verified: Not seen on screen. Bucket: `other`. Other fits: cosmetic.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Reset the hover state in tab_hidden, together with tab-switch-sends-no-focus-report.md. About 25
  lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## fault-count-forgotten-while-link-down.md

- Outcome: `fix spec`
- Assessment: A terminal keeps receiving data Farhelm cannot read, and the connection also drops. Time spent
  disconnected can count as time working well, so Farhelm may retry a few more times before showing the error with its
  Reconnect button. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. replay_complete
  (crates/gui/farhelm-gui/src/terminal/attached.rs ~1201-1213) arms the 15 s timer and stream_changed (1224-1295) marks
  the terminal not live without clearing it. The chat view does the same: went_live (direct_agent/view.rs:3615-3647)
  arms it and stream_changed (3650-3688) leaves it. R-QN2WF says the count is forgotten after a restart that stays live
  for 15 s, but the module docs (attached.rs:135-137) choose this on purpose: "A drop the stream recovers from meanwhile
  does not stop that clock, but its reattach going live starts it again." The test at terminal/attached/tests.rs:2310
  passes either way. Bucket: `other`. Other fits, at its bottom.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-QN2WF.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add a
  sentence to R-QN2WF that a drop in between does not stop the clock. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## scrollback-rule-contradicts-full-screen.md

- Outcome: `fix spec`
- Assessment: Farhelm's rules say that you can always scroll back to earlier output, without excepting a running
  full-screen program such as an editor. The app hides the earlier output until that program ends, as terminals normally
  do. Someone could 'fix' the app to match the wrong text. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. R-DQE5Y (CONTRACT/terminal-core.md:111 and :492): 'every retained line and the lost-output notice can
  be scrolled to'. hides_primary_history (grid-model lib.rs) is true for a live alternate screen, and viewport.rs
  first_content and notice then leave out history and the notice. The test the rule cites asserts 'primary history is
  hidden while the program runs' (attached/tests.rs:3162-3182). So the hiding is deliberate and the text overstates it.
  Bucket: `other`. other is right: a wrong rule text with no effect on users.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-DQE5Y.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in the
  rule that earlier output is kept but can't be scrolled to while a running program shows its full-screen display. No
  code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## wheel-dead-on-disconnected-terminal.md

- Outcome: `fix code`
- Assessment: An agent that handles the mouse itself loses its connection, and you want to scroll back through the
  screen that is still shown. The wheel does nothing, although the scrollbar and keyboard still work. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. wheel in crates/gui/farhelm-gui/src/terminal/attached.rs
  ~1470-1540 stops the event and returns when the program owns the wheel and the terminal is not live. The module docs
  ("The pointer") say the wheel still scrolls the kept screen. Narrowed: with an unreachable host the cover over the
  terminal takes the wheel by design, so this affects the reconnecting, stalled, refused and error states. Workarounds
  are the scrollbar and Shift+PageUp. Not verified: How many of the affected agents have any scrollback to show. Bucket:
  `other`. Other fits: rare with workarounds.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: When not live, fall through to scrolling the kept screen locally, plus a test. About 30 lines,
  tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## pointer-motion-counts-as-typing.md

- Outcome: `fix code`
- Assessment: You run a program that asks to follow every mouse movement. Just moving the mouse over its terminal clears
  your text selection, jumps to the bottom, and makes Farhelm think you typed, which can stop a dictated message from
  being submitted. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Mechanism
  confirmed in crates/gui/farhelm-gui/src/terminal/attached.rs: hover_moved (~4002) -> mouse_report (~3920) -> send_user
  (~1420-1435), which counts input, follows the bottom and clears the selection. mode_reports in
  crates/gui/farhelm-input-mapping/src/pointer.rs ~111 allows buttonless motion only when the program asked for all
  motion. Precedent: R-KAMR0 says buttonless pointer motion does not count as user input. R-D30DP submits only if "no
  terminal input arrived". Marked partly because I found nothing showing that a supported agent asks for all motion. Not
  verified: Which supported agents, if any, turn on all-motion reporting. A shell tab program such as an editor could.
  Bucket: `other`. Other fits: depends on the program.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Send buttonless motion without the typing side effects, plus a test. About 30 lines, tests
  included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## double-click-opens-link-twice.md

- Outcome: `fix code`
- Assessment: You double-click a web address in a terminal out of habit, and two browser tabs open instead of one.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The press handler in
  crates/gui/farhelm-gui/src/terminal/attached.rs ~4120-4215 records a link press whatever the click count, and returns
  before the count is considered; link_released (~2874) checks only that nothing was selected. A triple click would open
  a third. R-TDWGH already avoids a second browser tab from one click. Not verified: Whether the second click still
  reaches Farhelm once the browser has come to the front. Bucket: `other`. Other fits: annoying, not harmful.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Record a link press only for the first click of a series, plus a test. About 25 lines, tests
  included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## option-click-link-sends-arrow-keys.md

- Outcome: `fix code`
- Assessment: You hold Option (Alt) and click a web address in a terminal. The link opens, but Farhelm also sends arrow
  keys to the program, moving the cursor in what you were typing. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. The mouse-up listener in crates/gui/farhelm-gui/src/terminal/attached.rs ~2424 runs the
  Option-click cursor move (alt_click ~4440-4465) and then link_released. The cursor move clears the selection, so the
  link check still passes and both happen. Bucket: `other`. Other fits: only the cursor moves.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Skip the cursor move when a link press is pending, or alternatively not open the link when Option
  is held. About 25 lines, tests included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## changed-path-click-test-draws-first.md

- Outcome: `fix code`
- Assessment: If the text under your mouse changes just as you click a file path, Farhelm must not open the wrong file.
  It behaves correctly today, but the test lets the screen refresh first, so a later mistake in that protection could go
  unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/terminal/files/tests.rs:1373-1388 settles all work before the press, and GPUI's test mode
  redraws changed windows then (vendor/gpui/src/app.rs ~2495-2509). The product code is right: the press compares the
  shown link and requires the hover to be ready. The helper for clicking before a redraw (test_support.rs:907) is used
  in that file only for another case (1497-1498); terminal/attached/tests.rs:5631 shows the technique. R-M5XPE lists
  this test as its enforcement. Not verified: Not shown by breaking the guard and running the test. Bucket: `other`.
  Other fits: no user effect today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Click before the redraw using the existing helper, and check that nothing opens. About 35 lines,
  tests included.
- Execution: planned in `plans/queue/tests-gui-sessions.md`

## top-message-click-acts-underneath.md

- Outcome: `fix code`
- Assessment: A message is shown across the top of a terminal and you click it to make it go away. The click also
  reaches the hidden terminal text, so it can open a link you could not see or land in the agent's program. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. message_line in
  crates/gui/farhelm-gui/src/terminal/disclosure.rs:278-316 neither handles nor blocks the pointer, and its box
  (attached.rs ~2478-2490) spans the pane. The press handler (~4120) clears the message and also records the link
  beneath. In the chat view, links.rs capture_press (~1133), click_visibility (1168-1178) and pressed (1188) act the
  same. The tunnel notice in the same place already blocks the pointer. R-FQ0R9 covers only the status pills; R-9XT34
  says a failure stays until the next click. Not verified: The chat view's exact layout, and the finding's claim that a
  heading there can fold. Bucket: `other`. Other fits, near its top.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Let the message take the click and dismiss itself, while the wheel still scrolls the terminal. Do
  it with attachment-message-click-opens-link.md. About 80 lines, tests included.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## tunnel-open-holds-command-lane.md

- Outcome: `fix code`
- Assessment: In the desktop app you open a tunneled web page. Until the system has handed the page to your browser,
  your other clicks in Farhelm wait. If that takes over 30 seconds, the app drops and reopens its connection. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/tunnels.rs:469-473 waits
  for the native opener without a limit. The desktop app passes webbrowser::open (farhelm-desktop/src/lib.rs, about
  713), and webbrowser 1.2.4 uses a synchronous call on macOS. TunnelOpen runs on the ordered lane (operations.rs:273),
  and the client watchdog is 30 seconds (farhelm-helm-client/src/channel.rs:75). The test at tunnels.rs:1325 already
  assumes that the opener can block. The short wait is the likely effect; the 30-second reset should be very rare. Not
  verified: How long the macOS call blocks in practice, for example while a browser starts. Bucket: `other`. Other fits
  unless a slow browser start is shown to reset the connection regularly.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Put a time limit on the opener wait, or reply once the tunnel is listening and report an opener
  failure separately. About 40 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## reset-upload-report-rules-conflict.md

- Outcome: `fix spec`
- Assessment: When the connection to Farhelm's server breaks during an upload, the app tells you which file was cut off.
  Two rules say it should show only a general notice, so someone following them could remove that useful message.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-2N7QS: "the generic notice is the only
  report of what a break did to actions in flight"; R-EYM56: a file transfer in flight is "covered by the generic
  notice". R-6YTCT, R-EDBS2 and R-DYVZK want the upload reported. The app follows the latter: hand_over and take_carried
  in crates/gui/farhelm-gui/src/terminal/attachments.rs ~1073 and ~1108, pinned by the test
  a_reset_reports_a_cut_off_upload_in_the_new_agent_terminal. Bucket: `other`. Other fits: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-2N7QS, R-EYM56.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State the
  exception for uploads in both rules. Coordinate with keep-dictated-speech, which adds its own exception to the same
  two rules. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## text-size-step-garbles-kept-screen.md

- Outcome: `fix code`
- Assessment: Your terminal has lost its connection and still shows its last screen. You make the text larger or
  smaller, and the letters keep their old size inside the newly sized grid, so they overlap or spread apart until the
  terminal reconnects. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. set_metrics in
  crates/gui/farhelm-gui/src/terminal.rs:396-401 replaces the metrics and redraws without dropping shaped rows.
  invalidate_shapes (~1018-1023) is called only for a color change, and rows are shaped only when nothing is cached
  (~1235-1237). A connected terminal is resized and gets fresh rows; with no stream, fitted
  (terminal/attached.rs:979-1010) only stores the size. follow_text_size (attached.rs ~3110-3137) goes through
  set_metrics. Not verified: Not seen on screen; read from source. A live terminal probably shows the same for the
  moment before its resized screen arrives. Bucket: `other`. Other fits: rare and recovers on reconnect. What settles
  it: R-KG94Z (crates/gui/farhelm-gui/src/terminal/CONTRACT.md): "A step ... writes `terminal_text_size` to the helm and
  every terminal shows the new size at once."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Drop the cached shapes in set_metrics when the metrics change, plus a test. About 40 lines, tests
  included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`,
  the queue removal or the changelog fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## stop-and-tab-replies-beat-list.md

- Outcome: `fix code`
- Assessment: After stopping a session or closing a tab, the user can briefly still see the old state although Farhelm
  has said it is done. Pressing close again on a tab that is already gone shows a red error. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/sessions.rs ~3190-3222 (Stop) records only
  the cleared blocked mark, and ~5500-5570 (open and close tab) records nothing, while rename and restart record the
  fresh session. R-86HKJ requires every mutation to record its result before answering, and R-E2H8W says every change a
  command causes is on screen when its answer arrives. In crates/gui/farhelm-gui/src/terminal/set.rs the tab strip
  (~1921) and the all-tabs list (~3123) ignore the confirmed-closed marker that ~2049 and ~2807 consult, so a second
  press is sent and refused. Not verified: The length of the gap. From the code it is normally about a round trip or 200
  ms, and 3 s or more after a failed refresh. Not executed. Bucket: `other`. Top of 'other': ordinary actions, but it
  corrects itself quickly and loses nothing.
- Decision: One question settled 22 findings: "Should what's on screen catch up once the situation it describes is
  over?" The maintainer chose "Fix them all" on 2026-12-24: A message is tied to what it is about and goes away with it.
  For this finding that means `fix code`.
- Completion criteria: Shapes: (a) record the stopped session and the changed tab list before answering (~120 lines);
  (b) wait for one refresh before answering; (c) narrow the rules and only stop the closed tab's button from being
  pressed again (~25 lines). About 120 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## copy-key-suppresses-drag-notice.md

- Outcome: `fix spec+code`
- Assessment: You drag to select text in an agent that handles the mouse itself, then press the copy shortcut at once.
  Nothing is copied, and the hint explaining how to select text there never appears, just when you need it. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. drag_notice_released in
  crates/gui/farhelm-gui/src/terminal/attached.rs ~3624-3627 notes the user's position at release and waits 1.5 s; the
  key press counts as having moved on, so layers.rs (~1378, focus::has_moved_on) refuses and open_drag_notice (~3829)
  drops the hint. R-5QGED says "It appears on every such drag"; R-35JH4 "refuses an open once the user has moved on
  since that mark". docs/gpui/parity/terminal.md already lists it as a deviation. Bucket: `other`. Other fits: a missing
  hint, though a common one.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix spec+code`. In their feedback on the council's
  opinion, which doesn't change the scope, they added: "The only reason not to fix any such things would be a
  rarity/consequence versus extreme complexity tradeoff." Rules to change: R-5QGED.
- Completion criteria: Take the mark when the waiting time ends instead of at release (presses in the terminal already
  cancel the hint), and say so in the rule. About 35 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/terminal-links-open-whole.md`

## confined-agent-template-edit-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. An agent inside a sandbox or container must not change your shared
  launch templates, which later start sessions on your other machines. The test that claims to check every such request
  never tries an edit, so losing that protection would go unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. handle() refuses these requests through a hand-written matches! list that includes
  TemplateEdit (crates/farhelm-helm/src/agent_requests.rs:524-539), and write_template_for_agent has no such check of
  its own. confined_agents_reach_only_their_own_environment (from 16492) refuses Templates, TemplateCreate and
  TemplateDelete but never sends TemplateEdit. The edit at 16957 comes from an ordinary host. R-DFYFM names that test as
  its enforcement. Not verified: Not confirmed by a mutation run. Bucket: `other`. other is right: the shipped code
  refuses the edit.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add an edit of the stored 'elsewhere' template to the refused list and assert the templates are
  unchanged. Optionally make the list an exhaustive match so that a new request type has to choose. About 20 lines,
  tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## current-host-marker-test-asks-from-local-only.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. When an agent lists your machines, the one it runs on is marked. The
  test only asks from your own computer, so a mistake that always marked your own computer, even for an agent on a
  server, could go unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  the_production_handler_marks_the_asking_hosts_row asks only as the local host
  (crates/farhelm-helm/src/agent_requests.rs:7152-7183), although its doc says it catches a handler that marked 'the
  local row, or the first row'. A search for AgentVerb::Hosts finds no listing asked from an ordinary SSH host. The
  confined case (16549-16556) sees a single row, and the end-to-end relay test uses a scripted handler. Shipped code
  compares view.id with the asking host (5221-5236). Not verified: Not confirmed by a mutation run. Bucket: `other`.
  other is right: the shipped listing is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Ask from a connected SSH host as well, and assert that its row is the only one marked. About 30
  lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## agent-stop-reconnected-target-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. If a machine reconnects while you decide on an agent's request to stop a
  session there, Farhelm refuses to use the old approval. The test named as proof stops earlier for another reason, so
  it would miss that protection being dropped. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. R-YART0 cites a_waiting_stop_never_reaches_a_removed_entries_replacement
  (crates/farhelm-helm/src/agent_requests.rs, around 11211), which removes the host entry and expects NotFound from
  routing. The connection comparison comes after routing and answers Conflict (crates/farhelm-helm/src/sessions.rs,
  do_stop_session). sessions_tests.rs (around 2305) tests that comparison with an invented connection id, not that the
  agent path supplies the described one. Delete has the equivalent test (agent_requests.rs:8748); no Stop test
  reconnects its target. Not verified: Not confirmed by a mutation run. Bucket: `other`. other is right: the shipped
  check is present.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the Stop version of the Delete test, asserting Conflict with 'Nothing was stopped', and cite
  it from R-YART0. About 60 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## approved-request-origin-recheck-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. If the machine whose agent asked for something disconnects just as you
  allow it, Farhelm drops the approval. The last check that enforces this for creating, stopping, deleting and similar
  requests could be removed and no test would fail. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. approved() rechecks origin_is_live after the answer (crates/farhelm-helm/src/agent_requests.rs:3160-3182).
  The wait loop leaves as soon as an answer arrives, before its own origin check (approvals.rs, around 568), and a plain
  Allow is accepted without a liveness check (approvals.rs, around 795), so the recheck is not redundant. Of the two
  tests R-XC261 cites, one is refused on entry and the other uses a stub handler.
  host_add_origin_loss_before_receipt_refuses_both_sides (18534) covers host add's own separate check. The other tests
  that take the local host down (8712, 14134, 18339) do so after dispatch, for a description or after acceptance. Not
  verified: Not confirmed by a mutation run. Bucket: `other`. other is right: the shipped check is present.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Hold one approved cross-host request between the Allow and the recheck, as the host-add test
  does, drop the asking host, and assert the refusal and that nothing was sent. Cite it from R-XC261 and R-YB868. About
  80 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## agent-template-listing-shortcuts-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. Agents can list your templates and see which has the quick-launch mark
  and which number key opens it. The test checks only a template with neither, so if that information disappeared, no
  test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  agent_template_shortcut_only_edit_and_listing creates a template with quick launch and key 3, clears both, and only
  then lists it, asserting false and None (crates/farhelm-helm/src/agent_requests.rs:15629-15678). Those are the values
  a listed template starts with, so template_listing's projection (4135-4165) could go. R-W5QJT promises the mark and
  the key; its two tests check withheld command text and the command line's rendering of a hand-built reply. Not
  verified: Not confirmed by a mutation run. Bucket: `other`. other is right: the shipped listing is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: List once between the create and the clear, expecting the mark and key 3 on that template and
  neither on a second one. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## environment-clone-repository-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. When an agent copies a session living in a sandbox or container, the
  copy should get its own checkout of the same GitHub repository. No test copies such a session, so a mistake that
  starts the copy without the repository would go unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. clone_environment_for_agent maps the source's repository into the plan
  (crates/farhelm-helm/src/agent_requests.rs:4757-4760). The two tests that follow such a clone to its card (18012
  and 18137) use sources without a repository and do not assert the card's repository, and the third (17356) covers
  refusals. The container end-to-end test does not clone a session with a repository. R-PQX7A cites two of these tests.
  Not verified: Not confirmed by a mutation run. Bucket: `other`. other is right: no wrong behavior found.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Give the source in the existing clone test a repository and assert it on the approval card, and
  if easy in the launch request. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## agent-environment-launch-success-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. An agent can ask for a session in a new sandbox or container, and you
  approve it. Tests cover the approval and the failures, but none lets it succeed and checks that the agent gets the new
  session back, so a break in the normal case could ship. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. an_allowed_environment_launch_runs_the_launch_task (crates/farhelm-helm/src/agent_requests.rs:17199)
  ends in the stand-in's build refusal. The changed-place test and the clone recheck (18137) end in refusals too. A
  search for AgentAllowed, LaunchEnvironment, CreateEnvironment and --recipe finds no successful agent launch, in the
  end-to-end tests or elsewhere. The success projection and the 'still being set up' answer (from about 4960) are
  therefore uncovered. R-4K56R cites only 17199. Not verified: The absence elsewhere rests on searches. Bucket: `other`.
  other is right: no wrong behavior found.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Either a stand-in provider that succeeds with a scripted supervisor, asserting the new session's
  id, or one agent launch added to the existing container end-to-end test. A Tensorlake launch with automatic creation
  off would be a second case. About 180 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## template-aimed-at-environment-host-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. A sandbox or container made for one session must not become the
  destination of a saved template. The test described as covering this tries only a direct request, so the template half
  could break unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  template_host_identities and template_host_row skip session-owned hosts
  (crates/farhelm-helm/src/agent_launch.rs:71-88). ordinary_agents_cannot_delete_or_target_other_environments says 'no
  create or template' but sends only a direct create plus edits of a recipe template
  (crates/farhelm-helm/src/agent_requests.rs:16898-17000). The identity 'owned-install' appears only in the fixture
  (16450). Agents cannot normally save such a template, because resolve_host excludes those rows, so this is a second
  line of defense. Not verified: Not confirmed by a mutation run. Bucket: `other`. other is right: the shipped filter is
  present.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Store a template whose host is the sandbox's own identity in that test, and assert that creating
  from it is refused with no card and nothing sent. About 25 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## upload-short-frames-overflow-receive-queue.md

- Outcome: `fix code`
- Assessment: You drop a file of more than about 4 MB into a session. If the machine's disk is briefly slower than the
  transfer, the attachment fails with an obscure message about queued upload data, although nothing is wrong. You have
  to try again, and on a machine with a slow disk it can keep failing. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. The sender limits bytes, not pieces (crates/farhelm-helm/src/client.rs:4633-4672).
  The receiver's queue holds 129 pieces, and its own comment says a legal sender with small pieces can fill it
  (crates/farhelm-supervisor/src/service/uploads.rs:35-54). A full queue ends the transfer (service/connection.rs,
  around 440). Each piece is acknowledged only after its disk write. The relay sends whatever it holds whenever no more
  body data is ready (crates/farhelm-helm/src/uploads.rs, around 230). hyper 1.12.0 waits for the handler to take one
  body item before it reads the next (proto/h1/dispatch.rs:225-252), so each read normally ends in a short piece.
  Tunnels already limit by bytes (crates/farhelm-proto/src/tcp_relay.rs:1-5). R-YQ1ZW sets no piece count, so the
  receiver ends transfers that kept the rules. Not verified: How large the reads are in practice and how often a disk
  pause is long enough. An upload of well over 4 MB through a real HTTP connection with a delayed write would settle it.
  No existing test sends more than 4 MiB of short pieces. Bucket: `other`. other while the frequency is unknown. This is
  the finding of the batch most likely to deserve high: size and trigger are ordinary, and it can repeat on a slow disk.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Limit the receiver's queue by bytes, as tunnels do, or merge small pieces into the last queued
  one, and add a test with a held write and many short pieces. Fixing the receiving side also covers older helms. About
  130 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## open-url-lost-answer-says-retry-free.md

- Outcome: `fix spec`
- Assessment: An agent asks Farhelm to open a link on your computer, and the connection drops just as it opens. The
  agent is told that nothing happened and to retry, so the same page may open a second time. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. farhelm-proto lib.rs:2810-2812 lists opening a link as a request
  that changes nothing. agent_relay.rs:350, 481 and 528-540 therefore report a lost answer as 'unavailable', and the
  helm's client.rs:2790-2850 replaces even a successful answer with 'the host connection was replaced; retry'. R-8K281
  says 'Unavailable means a retry is free', with an exception only for changing requests. R-66SF7's reason is that there
  is nothing to double-apply, which is not true of opening a link. R-RNE2D classes it as non-changing on purpose.
  Bucket: `other`. other is right.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-8K281, R-66SF7.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State in
  R-8K281 and R-66SF7 that a link opened twice after a lost answer is accepted. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## openssh-floor-contradiction-blocks-overrides.md

- Outcome: `fix spec+code`
- Assessment: A user whose SSH settings for a computer say to run no command, take no input or go to the background
  cannot connect Farhelm to it. Farhelm overrides similar settings but leaves these alone to support SSH versions it no
  longer supports. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/ssh.rs ~113-131 leaves out SessionType, StdinNull and ForkAfterAuthentication because of the
  OpenSSH 7.6 floor. R-07TAA and R-VBQB6 state 7.6, while R-8VFFN (added 2026-11-19) requires the client of Ubuntu
  24.04, which is 9.6. The omission dates from 2026-10-02, before that rule. I ran 'ssh -G' on 9.6p1: it accepts the
  three overrides and they win over the settings file. Not verified: The failed connection itself; I resolved the
  settings but connected to nothing. Bucket: `other`. 'other' fits: these settings are rare on a computer used for work.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix spec+code`. Rules to change: R-07TAA, R-VBQB6.
- Completion criteria: Raise the stated minimum in both rules to match the supported systems and add the three
  overrides. About 30 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## late-ssh-answer-cut-off-by-question-deadline.md

- Outcome: `fix code`
- Assessment: A user answers an SSH sign-in question shortly before it expires. If the login is not finished when the
  question's time runs out, Farhelm ends it and says sign-in is needed, and the user must retry although the answer was
  in time and correct. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/ssh_sign_in.rs, InteractiveChild::run, sets the deadline when a question opens and does not
  renew it after an answer is sent. On expiry it returns sign-in needed, and the caller ends the process without
  checking whether a connection was made. The computer then stays frozen until an explicit retry (R-MX1T3, R-K0SBY), so
  the problem does not correct itself. Not verified: Read from the source, not executed. Bucket: `other`. 'other' fits:
  a retry works.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: After an answer is sent, extend the deadline to at least the ordinary connection timeout from
  that moment. About 30 lines, tests included.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## tailscale-mode-skips-match-host-blocks.md

- Outcome: `fix spec`
- Assessment: A user keeps a computer's user name, port or key in a conditional block of the SSH settings file that
  matches on its host name. When they turn on Tailscale for that computer in Farhelm, the block stops applying and
  sign-in fails or uses the wrong user name. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. crates/farhelm-helm/src/ssh/tailscale.rs ~153 passes the Tailscale address as HostName, and OpenSSH
  matches 'Match host' against that resolved name. With a scratch settings file, 'ssh -G' (OpenSSH 9.6p1) gave the
  block's user and port 2222 normally, and the default user and port 22 once HostName was overridden. Ordinary 'Host'
  blocks and 'Match originalhost' are unaffected. The detail of R-4B4CD says OpenSSH still reads its config for
  credentials and ports, and R-R70J7 names Match blocks. Not verified: A real Tailscale connection; I only resolved the
  settings. Bucket: `other`. 'other' fits: uncommon settings with a workaround.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-4B4CD.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. State the
  limit in the rule and suggest `Host` or `Match originalhost`. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## reconnect-card-hides-host-refusal-reason.md

- Outcome: `fix code`
- Assessment: You open a session whose terminal the machine's Farhelm service can no longer read. The machine answers
  with the reason, and may say that only restarting the service will help, but the app shows only that it will reconnect
  once the connection is back. Reconnect now changes nothing, and you look for a network problem that isn't there.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. host_attach_refusal gives two texts, the
  lasting one ending 'will not be until the supervisor restarts'
  (crates/farhelm-supervisor/src/service/handlers.rs:1727-1743). The helm copies it into the detach reason and sets
  tab_unavailable only for a shell tab (crates/farhelm-helm/src/terminal.rs:347-365). The client logs it at debug and
  drops it (crates/farhelm-helm-client/src/terminal.rs, the second Detached arm in serve). The card's words are fixed
  (crates/gui/farhelm-gui/src/terminal/chrome.rs:54, reconnect_line at 214). R-NVPBC requires the retries, and R-48MNQ
  fixes the title but does not say the reason may be withheld. Directly integrated agents lose their reason the same
  way. Not verified: How often a real installation reaches a lasting reason, and whether another notice in the window
  names the cause. Bucket: `other`. other fits: rare, nothing lost, and the retries are right.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Carry the last refusal's text in the reconnect status and show it as an extra line on the card,
  keeping the retries. The text already reaches the app, so no protocol change is needed. About 120 lines, tests
  included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## upload-starves-session-attach-on-slow-uplink.md

- Outcome: `fix code`
- Assessment: You attach a file of several megabytes to a session on a remote machine over a slow connection, then
  switch to another session there. Until the upload ends you see only the reconnect card, because the app gives up on
  each attempt after five seconds and asks again behind newer file data. It recovers by itself shortly after the upload.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The client gives an attach 5 s to send
  anything (crates/farhelm-helm-client/src/channel.rs:81; the catch-up bound in terminal.rs starts when serve begins).
  The helm sends nothing before the supervisor answers the attach (crates/farhelm-helm/src/terminal.rs, serve_term).
  Attach frames share one writer with upload data, and an upload may have 4 MiB unacknowledged. The comment on
  UPLOAD_ENQUEUE_FRAMES (crates/farhelm-helm/src/client.rs:206-232) says its limit does not bound bytes already in the
  pipe or ssh buffers. An attempt that got nothing counts as failed, so it climbs the reconnect ladder. Not verified:
  How much of the 4 MiB really sits ahead of the attach in the ssh and TCP buffers, which decides how slow the link has
  to be. It needs a run over a throttled link. Bucket: `other`. other is defensible; high could be argued, since the
  trigger is ordinary, but the state is temporary and open terminals stay attached.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Give the wait for an attachment's first message its own, longer bound (up to the 30 s watchdog),
  and keep 5 s between later messages. The fuller shape is a helm message saying the attach was answered, which starts
  the short bound. About 50 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## transfer-redirect-test-lacks-location.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. The app deliberately never lets its own service send your files or
  sign-in secret on to another address. The test meant to guard that would still pass if the protection were removed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The client sets redirect::Policy::none()
  (crates/farhelm-helm-client/src/transfers.rs, serve). The 302 case in a_refusal_carries_the_helms_status_and_words
  uses answer(), which writes only Content-Length and Connection (transfers/tests.rs:106-115, 459-498). No Location
  header appears anywhere in the test file, so a client that follows redirects would return the 302 unchanged as well.
  Not verified: That the redirect layer returns a 302 without a target unchanged is taken from the finding's reading of
  its source. Bucket: `other`. other is right: the shipped client does not follow redirects.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Answer with a redirect whose target is a second stub server, and assert that the second one never
  gets a connection. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## export-write-failure-cleanup-untested.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. When an export cannot be written, the app removes its hidden temporary
  copy, which may hold unencrypted credentials. If a later change broke that, no test would notice and the copy would
  stay in your folder. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-BX66A names
  a_failed_export_leaves_the_destination_alone as its enforcement. Its three cases (a 500 answer, a cut-short body, a
  dropped connection; crates/farhelm-helm-client/src/transfers/tests.rs, around 905) all fail before export_config
  reaches write_private_atomically, so the remove_file branch never runs. The success test
  an_export_is_written_whole_and_private does not reach it either. Not verified: Not confirmed by a mutation run.
  Bucket: `other`. other is right: the shipped cleanup is correct by reading.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Export a valid body to a destination that is a non-empty directory, so the final rename fails,
  and assert the error, the untouched directory and no leftover file. About 35 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## real-helm-tests-skip-collections-and-config.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. The tests that catch the app and its background service disagreeing
  leave out SSH sign-in questions and results, custom agents, and exporting or importing your configuration. A mismatch
  there could ship unnoticed, although the tests' descriptions say everything is covered. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The Collection enum has 13 members
  (crates/farhelm-proto/src/ui_channel.rs:353-394). a_command_s_changes_are_applied_before_its_reply_resolves says 'all
  ten' and checks ten; SshQuestions, SshSignInCompletions and CustomAgents are missing
  (crates/farhelm-helm-client/tests/real_helm.rs, around 189-225). 'config' appears in that file only as a channel
  setting, while the module doc of transfers/tests.rs:3-8 says the real routes are pinned there. R-SHJD9's helm-side
  test the_snapshot_on_open_holds_every_collection_as_served covers the helm's half. Bucket: `other`. other is right:
  partly covered by the helm's own tests.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the three lists, through an exhaustive match so a new one has to be added, and one export,
  inspect and import round trip against the real helm. About 100 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## fake-terminal-repeats-replay-complete.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. The app's tests use a stand-in for the real terminal connection, and it
  can say twice that old output has finished loading, which the real one never does. A test could therefore check
  something that cannot happen and miss a real mistake. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. replay_complete in crates/farhelm-helm-client/src/fake/terminal.rs:307-312 never checks replay_ended,
  while replay_idle (318-328) asserts it. The real stream emits the event only when catch_up.take() returns something
  (crates/farhelm-helm-client/src/terminal.rs, serve). The parity note in terminal/tests/parity.rs:12-20 excludes timing
  but not this. Not verified: No GUI test was found relying on the difference; this was a search, not a run. Bucket:
  `other`. other is right: no user effect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Make the stand-in ignore a marker once the replay has ended, as the real stream does, and add a
  repeated and a late marker to the parity script. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## import-column-order-untested.md

- Outcome: `fix code`
- Assessment: Importing settings copies many values per host, including permissions. If a future change swapped two of
  them, a permission could be turned on that you never gave, and no test would notice. The current order is correct for
  hosts. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/store/config_bundle.rs: every_carried_column_is_written_by_an_import (about 4167-4210) checks
  column names only. Another test reads only commands_without_asking (about 4808), another compares the sum of five
  grants (about 5069), the fixture sets only claude_trust (3811), and the preferences test (about 4889) checks a few
  values. I compared SSH_HOST_INSERT (3248-3254) and CHECKOUT_UPDATE (3256) with their parameters (3361-3383, about
  3405-3420): both are in order. Not verified: I did not compare all 35 preference bindings by hand. Bucket: `other`.
  Other fits, since today's order is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add one export and import round trip with a distinct value in every field, permissions included.
  About 80 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## import-removed-host-case-masked.md

- Outcome: `fix code`
- Assessment: Before an import replaces your hosts, Farhelm checks that the list has not changed since you confirmed.
  The test for a host removed meanwhile also contains an added host, so it would pass even if removals went unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/store/config_bundle.rs, about 5621-5655: the stale list is {old_ssh, 9999} while the rows are
  {old_ssh, new}, so the two differ in both directions. The production check at about 876 compares for equality and is
  correct. Bucket: `other`. Other fits.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Use {old_ssh, new, 9999} as the stale list so that only the removal differs. About 4 lines, tests
  included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## podman-claim-images-helpers-untested.md

- Outcome: `fix code`
- Assessment: If the account behind a Podman host changes, Farhelm refuses to switch while old images or helper
  containers still need cleaning up. If that refusal broke for those two kinds, they could be left behind using disk
  space, and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The
  guards are in crates/farhelm-helm/src/store/podman.rs (about 453 and 477) through referenced_place_reason (350-385).
  The only test for R-H69T6 pins the place with a session container (about 888). environment/podman/tests.rs:1573 covers
  removal and retargeting, and the moved-place build test (about 1925) does not settle a moved claim. Bucket: `other`.
  Other fits.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Repeat the changed-account and duplicate-account assertions with a retired image, then with a
  helper container. About 50 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## podman-prepared-create-wrong-claim-untested.md

- Outcome: `fix code`
- Assessment: Farhelm refuses to start a prepared container if the account behind the Podman host has changed. The test
  only covers a host with no recorded account, so losing the comparison itself would go unnoticed. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/store/podman.rs:1140-1168 tries only
  before any claim exists; the SQL check is at about 567-570. The other caller, environment/podman/tests.rs:615, uses a
  matching claim. The refusal text in environment/podman.rs (about 1528) is untested. A second identity check on the
  engine side limits the harm. Bucket: `other`. Other fits.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Claim a different account first and expect the start to be refused. About 15 lines, tests
  included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## import-digest-order-untested.md

- Outcome: `fix code`
- Assessment: When you confirm a settings file, Farhelm promises to refuse any other file before unpacking it. The tests
  would still pass if a swapped file were unpacked first and refused afterwards. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. load_config_bundle
  (crates/farhelm-helm/src/store/config_bundle.rs:753-775) checks the digest first, which is correct. The store test
  (about 5659-5684) and the route test (config_routes_tests.rs:276-289) use only valid exports, so neither fixes the
  order. Bucket: `other`. Other fits.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Also load bytes that are not an archive with a wrong digest and expect the mismatch refusal.
  About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## container-second-create-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: Farhelm must not create a second container while the first creation may still be running. If that
  protection broke, users could get duplicate containers and the tests would still pass. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/environment/podman/tests.rs:459-590: the
  retry passes no prepared image (about :525-532) and asserts only is_err(). In podman.rs (about :1500-1508) the check
  for a possibly running creation is followed by a requirement for a prepared image, so the retry fails for the second
  reason if the first is removed. No other test looks for the 'may still be running' refusal on create. Not verified:
  The check was not removed to watch the test pass. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Retry with a prepared image and assert the refusal's text. About 12 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## untouched-destination-save-reverts-pending-change.md

- Outcome: `fix spec+code`
- Assessment: You change a machine's address while it is busy, and the change waits. If you open the field again and
  save without editing, the old address it still shows is sent too and undoes your change. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/gui/farhelm-gui/src/hosts/settings.rs:1033 (`save_field`)
  skips an untouched save only for the alias, not for the destination. crates/farhelm-helm/src/hosts.rs around
  :1113-1163 keeps the first change waiting after answering that it is still waiting, so the second queues behind it and
  lands last. R-G409B states the protection only for the alias. Not verified: Not run; the order in which the two
  waiting changes land is read from the code. Bucket: `other`.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix spec+code`. Rules to change: R-G409B.
- Completion criteria: Treat saving an untouched destination as Cancel, as for the alias, and extend the rule to it.
  About 25 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/host-settings-keep-edits.md`

## agent-host-remove-rename-rules-disagree.md

- Outcome: `fix spec`
- Assessment: An agent asks to remove a host, you rename the host, then you allow the request, and the host is removed.
  That is intended, but two sentences in the rules say the request must then be refused. Someone following them could
  "fix" behavior that is right. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-ZC715
  (farhelm-helm/src/manager/CONTRACT.md) says both checks refuse "if the destination, or a field the card showed,
  changed during the wait", and R-4H358's summary says the same of "a host edit or remove". The removal card shows the
  host's name (approvals/model.rs, HostRemove facts). R-4H358's detail says "a remove still goes ahead after a rename",
  R-N4JZD pins only the destination, and the code agrees with those (agent_requests.rs `remove_host_for_agent` compares
  the destination only). Bucket: `other`. `other` is right; the behavior itself is the intended one.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-ZC715, R-4H358.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. In R-ZC715
  and in R-4H358's summary, say that the shown-field check is for edits and that a removal compares only the
  destination. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## session-ids-logged-unescaped.md

- Outcome: `fix code`
- Assessment: A misbehaving or hostile host can report a session identifier containing invisible or direction-changing
  characters. Farhelm writes it to its log as is, so someone reading the log could be misled about which session an
  entry concerns. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The raw ID is logged at
  crates/farhelm-helm/src/uploads.rs:273, 286, 316 and 357 and ntfy.rs:257, 261 and 270. bare_session_id_problem
  (crates/farhelm-proto/src/session_ref.rs, about 100) refuses only empty, overlong, control-character and dot-segment
  IDs, so line breaks are already excluded but invisible and direction-changing characters are not. Sibling code escapes
  with peer_text (sessions.rs:2246). Bucket: `other`. Other fits. What settles it: R-RJVZX: "Session IDs must not inject
  log lines or disguise themselves in logs with invisible or direction-changing characters; meet this the simplest way
  (rejecting non-printable-ASCII IDs, or the logger's escaping)."
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Escape the ID with the existing helper at the seven places, or refuse IDs outside printable ASCII
  where they enter, which would end this kind of finding. About 35 lines, tests included. Size gate: if the diff goes
  over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog
  fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## tunnel-port-survives-lost-session-delete.md

- Outcome: `fix code`
- Assessment: A user deletes a session that had a local port forwarded, and the connection drops before the answer
  arrives. The session is gone, but the port on the user's computer stays occupied until Farhelm quits; connections to
  it are simply closed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. In
  crates/farhelm-helm/src/sessions.rs, delete_session_teardown returns early on an error, before forget_deleted_session,
  which holds the only per-session tunnel close. The late-answer handler (sessions/sandbox.rs,
  observe_expired_delete_notice) records only a notice, and the later refresh that drops the session closes no tunnel.
  Other closes are only for a whole host, revoked consent, import and shutdown (hosts.rs:1817, preferences.rs:338,
  config_routes.rs:447, lib.rs:1704). Each accepted connection looks its session up again and is dropped, so nothing
  reaches a wrong target. R-05VEM requires a successful deletion to close the listener. Not verified: Not executed.
  Bucket: `other`. 'other' fits: no wrong target and no exposure.
- Decision: One question settled 25 findings: "Can these very rare cases stay as they are, although the result would
  matter?" The maintainer chose "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" on
  2026-12-24: Fixes the cases where Farhelm acts on a machine or service it didn't check, weakens an approval, leaves an
  agent running unseen, or loses your words or a control you need. Leaves lost notices after a double failure, very
  narrow moments, and what you accepted before. Retry on a failed sandbox deletion is among the 13; you called it
  harmless twice in November. For this finding that means `fix code`.
- Completion criteria: Close a session's tunnels when a late delete answer succeeds and when a complete refresh shows
  the session gone. About 80 lines, tests included.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## tunnel-origin-binding-untested.md

- Outcome: `fix code`
- Assessment: When an agent asks to open a web page through a tunnel, your approval counts only for the connection that
  asked. If that check disappeared, an old approval could act on a newer connection, and no test would notice.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The check is in open_from
  (crates/farhelm-helm/src/tunnels.rs:380-388). Its test (2034-2139) moves the session, so routing fails first and the
  test sees NotFound, not the Conflict this check returns. No other test reaches that branch; open_agent_url is called
  only from browser.rs:163 and this test. R-GR4N4 names only this test. Bucket: `other`. Other fits, since the check
  itself is present and correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Hold the request, reconnect the same host and session, then expect the conflict refusal with no
  tunnel and no browser opened. About 80 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## upload-filename-forwarding-untested.md

- Outcome: `fix code`
- Assessment: When you upload a file to a session, its name should travel with it. If the name were dropped on the way,
  the file would arrive without it, and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. crates/farhelm-helm/src/uploads.rs:194-196 forwards the name. The successful-upload test sends
  screenshot.png (527), but its fake host ignores the name (about 467-476). The test at 1750 covers only a missing name.
  The client tests check only what the client sends (crates/farhelm-helm-client/src/transfers/tests.rs:443 and 723).
  Bucket: `other`. Other fits.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Check the received name in the successful-upload test, using a name that needs encoding. About 5
  lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## ssh-sign-in-collections-round-trip-untested.md

- Outcome: `fix code`
- Assessment: When a host needs an SSH sign-in, the app learns about the question and its outcome through live updates.
  If the two sides stopped agreeing on their format, a finished sign-in might not show, and no test would notice.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The round-trip test in
  crates/farhelm-helm/src/ui_channel_tests.rs:3694-3876 omits both sign-in collections. Partly covered: questions are
  exercised by ssh_answers_reach_only_the_waiting_attempt (about 2695). Completions appear only as an empty collection
  (1590, 1631), or in HTTP-only tests (provisioning.rs, about 7130; automatic_sign_in.rs:273). The app's tests build
  their own keys. R-SHJD9 and R-ZE775 name the round-trip test. Bucket: `other`. Other fits.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add one sign-in question and one completion to the existing round-trip test. About 40 lines,
  tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## retry-rules-misstate-respawn-and-writes.md

- Outcome: `fix spec`
- Assessment: A reader would conclude that only Retry brings back a host connection that crashed, and that Retry saves
  nothing. In fact a routine refresh also brings it back, and Retry clears saved sign-in and shutdown marks. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/manager/CONTRACT.md:
  R-2K0SM says nothing else restarts a retired actor, but sync_registry restarts dead ones (manager.rs:2244-2290) and
  R-PM4WD relies on that. R-VW8VG says Retry writes nothing, but nudge_now clears the stored sign-in mark (:3873-3879)
  and revives the host (:3953-3957), as R-K0SBY and R-MX1T3 require. Bucket: `other`. Fits `other`.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-2K0SM, R-VW8VG.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Correct the
  two sentences. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## status-pair-test-single-threaded.md

- Outcome: `fix spec`
- Assessment: Farhelm promises that a host's state and its connection are always read as a matching pair. A change that
  broke this could go unnoticed, because the test never reads while a change is happening. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The test at crates/farhelm-helm/src/manager.rs:16707-16812 runs on
  a paused single thread, so no reader can land between two writes. It is the only test R-VDBMV cites. The code is
  correct today: status() (:2689-2711) takes one borrow, and publishing uses one update. Bucket: `other`. Fits `other`,
  at the low end.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix spec`. Rules to change: R-VDBMV.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say the
  single-snapshot property is held by review. Alternative: a multi-threaded sampling test, about 50 lines and
  probabilistic. No code change.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## no-further-dial-tests-look-too-early.md

- Outcome: `fix code`
- Assessment: Farhelm must stop contacting hosts you removed or that it has set aside. Several tests look before an
  unwanted attempt could have happened, so a regression that kept contacting them could pass. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/manager.rs :12441-12447 and about :14389,
  :14747, :16219, :16561, :16622 and :16922 each jump the clock and yield once, but an actor first needs a database read
  on another thread. The test at about :14747 is the only one R-Y54PP cites. The automatic-start tests at :17885 and
  :17962 count at once. A test at about :13773 documents this same trap. Not verified: No early check was shown to miss
  an injected regression; that needs a run. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Replace each clock jump and single yield with a paused-clock sleep over the window. About 35
  lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## stale-sign-in-freeze-repair-untested.md

- Outcome: `fix code`
- Assessment: When a host that needed sign-in connects again, Farhelm must drop the saved sign-in block. If that broke,
  a working host could ask for sign-in again after a restart, and the test would still pass. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The test at crates/farhelm-helm/src/manager.rs:11889-11923 uses
  Retry, and nudge_now clears the saved mark first (:3873-3879), so the repair, lift_stale_sign_in_freeze (:4795, called
  at :4985-4986), has nothing to do. R-MX1T3 cites this test. Not verified: The repair was not removed to watch the test
  pass. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Reconnect by dropping the test's connections instead of pressing Retry. About 8 lines, tests
  included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## flicker-alert-test-uses-quiet-baseline.md

- Outcome: `fix code`
- Assessment: Farhelm should not send a phone alert for a session that needed you only for an instant. The test would
  pass even if it did, because the first state after turning alerts on never sends one. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/ntfy_tests.rs:1360-1430 turns alerts on and
  at once sets the session waiting, with no refresh between, so that wait is the silent baseline. The policy test
  settle_flicker_and_reentry covers the rule in isolation, not the sender. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Complete one refresh before the first change. About 3 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## abandoned-download-sweep-test-misses-part-files.md

- Outcome: `fix code`
- Assessment: If Farhelm is killed during a download, the half-finished file should be removed next time. If that
  cleanup broke, no test would notice, and leftover files could take up disk space. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. abandoned_staging_files_are_removed_on_first_use
  (crates/farhelm-helm/src/provisioning/release_payloads.rs, about 2970-3003) plants the .part and .bin.part files of
  the same download it then requests. That request recreates and renames both names itself (File::create at about 740,
  rename at about 794, and the staged file at about 838-856), so they disappear without the sweep (about 1113). Only the
  .tmp file exercises the sweep. Not verified: Judged from source, not by disabling the sweep. Bucket: `other`. `other`
  is right: the cleanup works today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Plant the partial files of a different platform's download than the one requested. About 5 lines,
  tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## checksum-size-limit-tests-pass-without-limit.md

- Outcome: `fix code`
- Assessment: Farhelm refuses oversized checksum files so that a broken or hostile download server can't fill its
  memory. If one of those limits were removed by mistake, the tests would still pass. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. In crates/farhelm-helm/src/provisioning/release_payloads.rs,
  fetch_capped (528-541) gives the same refusal for the announced and the streamed size, so its test (2798-2819) can't
  tell which check worked. The test for the saved file (3704-3745) uses filler that would count as a miss even without
  the limit in read_capped (1426-1432). Not verified: Taken from the finding, not checked: that the test server can
  already announce a false length. Bucket: `other`. `other` is right: the limits themselves are in place.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Test each check alone: a false announced length with a small body, a stream with no announced
  length, and an oversized saved file that would otherwise be accepted. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## unreadable-cached-binary-test-never-reads.md

- Outcome: `fix code`
- Assessment: If a saved Farhelm download can't be read, Farhelm should simply fetch it again. If that broke, host setup
  would fail until you deleted the file by hand, and no test would notice. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. The cache check (crates/farhelm-helm/src/provisioning/release_payloads.rs:1402-1416)
  first requires a regular file and only then reads it. The test (about 2943) puts a directory there, so the first
  condition fails and the handling of a read error is never reached. Bucket: `other`. `other` is right: the product
  behaves correctly.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Use a regular file without read permission, and skip the case when the test runs as root. About
  12 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## second-ssh-spelling-times-out-behind-question.md

- Outcome: `fix code`
- Assessment: A sign-in question for a computer is open, and the user adds the same computer under another name. The
  second attempt waits 15 seconds and fails with a vague message about waiting for a turn, not saying that the open
  question must be answered first. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/ssh_sign_in.rs:202-206 waits for the shared sign-in lock and fails with 'waiting for an SSH
  sign-in turn'. setup_sign_in.rs limits the wait to 15 s, and a draft from Add host never joins an existing attempt
  because joining requires a registered entry. The app shows the raw error text. The lock is intended (R-TEF1W); the
  message falls short of R-0GZCQ's concrete, actionable error. Not verified: That two given spellings resolve to the
  same shared connection; it depends on the user's settings. Not executed. Bucket: `other`. 'other' fits: very rare, and
  answering the first question resolves it.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say that another sign-in question for this computer is open and must be answered or cancelled
  first. About 15 lines, tests included.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## mac-supervisor-plist-test-omits-settings.md

- Outcome: `fix code`
- Assessment: On a Mac host, Farhelm's background service must start at login and find its tools. If a change dropped
  the start-at-login setting, the tests would still pass, and after a restart your Mac host would stay offline.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The test at
  crates/farhelm-helm/src/provisioning/macos.rs:560-575 checks AbandonProcessGroup, ExitTimeOut, SuccessfulExit, two
  paths and the removal of FARHELM_SESSION_ID. It doesn't check RunAtLoad or the background setting (95-96), PATH (66),
  or the agent and tab variables, and no other test mentions them. R-PRQAD and R-GGEHB name this test as their check.
  The start without a refresh (R-5Z512) has no test either. Bucket: `other`. `other` is right: the shipped configuration
  is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Compare the whole generated configuration with an expected text. Leave the untested start variant
  out. About 25 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## mac-reboot-measurement-last-observation-times-out.md

- Outcome: `fix code`
- Assessment: No Farhelm user sees this. A maintainer measuring how a Mac behaves after a reboot can get a failed run,
  with the later measurements missing, just because the observation window reached its normal end. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/provisioning/tests/macos_real_tests.rs
  ~1160-1178 gives each observation whatever is left of the window as its budget, and the observation asserts that it
  finished within the budget (~1034-1037). A last observation started with a fraction of a second left therefore panics,
  which skips the later launch-agent and recovery measurements. Cleanup still runs. Not verified: How often the last
  observation gets too small a budget; only a real Mac run shows that. Bucket: `other`. 'other' fits: test tooling only.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: End the window when less than one observation's budget remains, or give every observation a fixed
  budget. About 8 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## uninstall-stops-unmatched-supervisor.md

- Outcome: `fix code`
- Assessment: On a Linux host you started a second Farhelm service by hand, with its own data folder, and connected
  Farhelm to that one. When you uninstall, Farhelm checks the sessions of the service it's connected to, but stops the
  installed one. Sessions running under the installed service would end without having been checked. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. uninstall_plan
  (crates/farhelm-helm/src/provisioning/service.rs:2436, unit checks 2640-2712) only requires the unit to be active and
  loaded from the planned file. The inspection (backend.rs, about 3636) returns ActiveState and FragmentPath, no process
  or data folder, so nothing ties the unit to the answering supervisor. The stop after the reload ends everything in the
  unit's control group (R-VFTYR). The missing comparison is confirmed. Not verified: No route to live sessions was
  established: whether two supervisors of one user can be arranged so that Farhelm connects to the hand-started one
  while the planned unit is active was not shown. Bucket: `other`. `other` fits while the route is unestablished. A
  demonstrated route to stopping live, unchecked sessions would make it `highest`, so the maintainer should see that
  before it is discarded.
- Decision: One question settled 25 findings: "Can these very rare cases stay as they are, although the result would
  matter?" The maintainer chose "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" on
  2026-12-24: Fixes the cases where Farhelm acts on a machine or service it didn't check, weakens an approval, leaves an
  agent running unseen, or loses your words or a control you need. Leaves lost notices after a double failure, very
  narrow moments, and what you accepted before. Retry on a failed sandbox deletion is among the 13; you called it
  harmless twice in November. For this finding that means `fix code`.
- Completion criteria: Have the inspection report the unit's main process and compare it with the connected supervisor,
  and refuse on a mismatch. About 50 lines, tests included.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## timeout-kill-test-asserts-only-text.md

- Outcome: `fix code`
- Assessment: When a setup command takes too long, Farhelm must stop it and everything it started. If that broke,
  commands could keep running in the background, and the test would still pass. Confirmed. Checked on main (`230cbcdb1`)
  by reading the code, not reproduced. child_capture_bounds_output_and_reaps_timeouts
  (crates/farhelm-helm/src/provisioning.rs about :9940-9982) checks only the 'exceeded' and 'timed out' text. The kill
  is in provisioning/backend.rs:2399-2440 through terminate_child (about :2685-2700).
  transfer_capture_stall_kills_descendants_despite_output (provisioning.rs:10505-10547) does check, but only for file
  transfers. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Reuse the transfer test's check that a started child process is gone. About 28 lines, tests
  included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## uninstall-leaves-host-tunnels-listening.md

- Outcome: `fix code`
- Assessment: You forwarded a port from a session on a host, then uninstalled Farhelm from that host. The host
  disappears from Farhelm, but the local port stays taken until you quit. Links to it no longer work, and another
  program can't use that port. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Remove
  closes tunnels through close_removed_host_locked (crates/farhelm-helm/src/hosts.rs:1794-1797, 1816-1819). Uninstall's
  last step (provisioning/service.rs, about 4056) calls delete_registered_host (2967) and forget_deleted_host_locked
  (3005), and neither touches tunnels. The only other bulk closes are in preferences.rs:338, config_routes.rs:447 and at
  shutdown (tunnels.rs:226). R-790N1 says uninstall forgets the host "under the same rules as Remove". R-C5RDQ keeps a
  tunnel until its session is deleted, Farhelm quits or the user closes it. Not verified: Not run. Uninstall requires
  that no sessions are running, so a leftover forward belongs to a session that had already stopped. Bucket: `other`.
  `other` is right: a stuck local port that quitting Farhelm frees.
- Decision: One question settled 16 findings: "Should Farhelm close the remaining gaps where something of yours is lost,
  exposed, left running or left billing?" The maintainer chose "Close them all, and remember which key each sandbox
  belongs to" on 2026-12-24: “Not found” counts as deleted only under a key that is known to reach the sandbox, build or
  snapshot. Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and
  asks first. If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money. The size is a rough guess. For this finding that means `fix code`.
- Completion criteria: Close the host's tunnels in the shared step that forgets a host, so Remove and uninstall behave
  alike. About 45 lines, tests included.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## linux-setup-skips-host-recheck.md

- Outcome: `fix code`
- Assessment: You prepare a setup for a Linux host, and before you confirm, its address starts to lead to a different
  machine. Farhelm uses the old plan on the new machine. It may create folders in the wrong place or install a program
  that can't run there, and then fails after waiting 30 seconds. On a Mac it would notice and stop. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. In revalidate
  (crates/farhelm-helm/src/provisioning/service.rs), the arms for a host with no supervisor inspect the host again only
  if the plan is for macOS (3363, 3509). On Linux the frozen plan runs unchecked. R-1NQV8 and R-FPR86 name no platform,
  while R-4G4QQ, R-CAMDZ and the comment at plan.rs:519 speak of Macs only. When a supervisor answers, its recorded
  identity is still compared. Not verified: That the service start reports success for a program that can't run is
  general systemd knowledge. SSH's own host key check may stop the changed machine first. Bucket: `other`. `other` is
  right as recorded. It can write to a machine the user didn't inspect, but no loss was shown; an established loss would
  make it `highest`.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: Inspect again on Linux too and compare processor and home folder. Or narrow R-1NQV8 to Macs
  (about 3 lines). About 50 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## add-host-takeover-test-omits-request.md

- Outcome: `fix code`
- Assessment: When you add a host that another Farhelm controls and confirm taking it over, control must move to you. If
  the confirmation stopped doing that, the test would still pass. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. takeover_discovery_waits_for_one_user_confirmation
  (crates/farhelm-helm/src/provisioning.rs:5893-5960) checks the reply, the saved host and that the confirmation works
  once, but not that a takeover was requested. The request is made in provisioning/service.rs (about :1608-1612) and
  armed in manager.rs (about :3763-3777). The only other test caller is the opt-in macOS test (macos_real_tests.rs:744).
  R-T95MM cites this test. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Let the test's fake host answer and assert that the connection asked to take over exactly once.
  About 40 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## stale-update-plan-lifecycle-check-untested.md

- Outcome: `fix code`
- Assessment: If you open the update question and the sandbox is suspended or deleted before you confirm, Farhelm must
  refuse. If that recheck were lost, it could start updating a host that should be left alone, and no test would notice.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The recheck is
  require_provisionable_lifecycle in crates/farhelm-helm/src/provisioning/service.rs (about :3397). The lifecycle tests
  in provisioning.rs (:5630-5722, :5727-5790, :5806-5872) cover new update plans and older setup plans only. I looked at
  every test that confirms an update; none changes the host's lifecycle between plan and confirm. R-WP8W5 says
  'including when rechecking a plan made before the seal'; R-C4QBW is related. Not verified: Whether a later guard would
  still refuse if this one were removed was not run. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add an update-plan case to the existing test that confirms an older setup plan. About 40 lines,
  tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## offline-uninstall-peer-check-untested.md

- Outcome: `fix code`
- Assessment: Uninstall must stop if the Tailscale name now points to a different machine. This is tested only while
  Farhelm is connected; if the check broke for a host whose service has already stopped, files could be removed from the
  wrong machine. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift (crates/farhelm-helm/src/provisioning.rs about
  :8250-8400) has six cases, all with a live connection. The path without one pins the peer separately
  (provisioning/service.rs about :2558, through pin_uninstall_target at :2355).
  an_unconnected_host_is_refused_unless_its_unit_file_is_gone (about :8648) does not use Tailscale. R-HMDVC covers 'even
  when continuing after the supervisor has stopped'. Not verified: The code itself looks correct; no fault was found or
  injected. Bucket: `other`. Fits `other` as a test gap; the behaviour it guards is destructive.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add an unconnected case with a changed peer to the existing test. About 55 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## uninstall-different-identity-untested.md

- Outcome: `fix code`
- Assessment: Uninstall must refuse if the machine now holds a different Farhelm installation than the one you added. If
  that check broke, it could remove someone else's installation, and no test would notice. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The check is `if host_identity != row.host_identity` in
  crates/farhelm-helm/src/provisioning/service.rs (about :2500). The test in provisioning.rs (about :9182-9230) tries
  only a missing identity (:9209); :9279 uses another identity for a host that has none saved;
  uninstall_refuses_a_host_with_an_identity_problem (about :8996) is refused earlier. No test has two different
  non-empty identities. R-G0382 states the promise. Not verified: The code itself looks correct; no fault was injected.
  Bucket: `other`. Fits `other` as a test gap; the behaviour it guards is destructive.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a case with a different non-empty identity to the existing test and cite it from the rule.
  About 14 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## remote-update-test-accepts-skipped-install.md

- Outcome: `fix code`
- Assessment: The test that updates Farhelm on a real remote machine would pass even if the update skipped copying the
  new version. Users could then be told an update succeeded while the old version stayed. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The update part of the opt-in SSH test
  (crates/farhelm-helm/src/provisioning.rs about :15600-15660) says a completed run means the files moved. But steps can
  end as Skipped (provisioning/backend.rs:1648, :1711), and the run is Completed all the same (provisioning/service.rs
  about :3880-3916). Not verified: The test was not run; it needs a real SSH target. Bucket: `other`. Fits `other`.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert that the copy and install steps ended as completed, not skipped. About 8 lines, tests
  included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## unit-guard-failure-cleanup-untested.md

- Outcome: `fix code`
- Assessment: Nobody using Farhelm would see this. If the safety net that cleans up after a failed test stopped working,
  its own test would still pass, and developers' machines could collect leftover background services. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/provisioning.rs:14578-14586:
  planted_failure calls guard.cleanup() itself before it fails, and the guard's Drop returns at once when already
  cleaned. teardown_guard_runs_on_failure (about 15908-15960) therefore passes even with an empty Drop. No other test
  covers Drop. Not verified: Judged from source; the mutated guard was not run. Bucket: `other`. `other` is right:
  maintainer tooling only.
- Decision: One question settled 52 findings: "How much should be spent on faults in the maintainer's own tools?" The
  maintainer chose "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" on
  2026-12-24: Keeps the November 21 rule and counts a check that passes wrongly as corrupt evidence. For this finding
  that means `fix code`.
- Completion criteria: Let the planted failure bail out without cleaning up, so that only the guard's Drop can do it.
  About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## staging-sweep-hard-link-test-too-fresh.md

- Outcome: `fix code`
- Assessment: Farhelm clears old temporary files left from preparing host installs, and must leave alone files that are
  links or have a second name. If that protection were removed by mistake, no test would notice. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. prune_stale_staging
  (crates/farhelm-helm/src/provisioning/payloads.rs, about 392-430) checks file type, link count, then age. The test
  (provisioning.rs:16441 on) ages only the plain stale file; the hard link and the symlink are fresh, so the age check
  alone keeps them. Not verified: Judged from source, not by mutating the check. Bucket: `other`. `other` is right: the
  product code is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Give the hard link and the symlink an old modification time in the test, as the stale file has.
  About 18 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## step-progress-test-ignores-feed.md

- Outcome: `fix code`
- Assessment: While a host is being set up, each step should tick over on screen as it happens. If a change broke those
  live updates, so that the list stood still until something else refreshed it, this test would still pass. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/provisioning.rs:14228-14268
  takes the feed revision before the probe and the start of the run. Starting a run already raises the revision
  (service.rs, about 2917), so the assertion holds without the raise in set_step (service.rs, about 4228-4246).
  ui_channel_tests.rs covers part of the path, but through set_step_for_test. Not verified: Judged from source, not by
  removing the update. Bucket: `other`. `other` is right: the product works today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Take the revision once the run is admitted and assert that a step change alone raises it. About
  15 lines, tests included.
- Execution: planned in `plans/queue/tests-host-setup.md`

## replace-says-deleted-source-still-exists.md

- Outcome: `fix spec+code`
- Assessment: A user replaces a session, and the original disappears by another route before Farhelm removes it. Farhelm
  says that both sessions still exist, although only the new one does. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/farhelm-helm/src/sessions.rs ~5325-5385 (finish_replacement) treats a
  not-found answer as success only for sandbox-owned hosts (R-SQ92G, R-JA8WQ); elsewhere it reports that both sessions
  still exist. The supervisor answers not-found exactly when the session is absent
  (crates/farhelm-supervisor/src/service/handlers.rs ~1405-1416). R-WBB7X says a refused delete leaves both, which is
  untrue for this refusal, so the code follows the rule and the rule needs changing too. Not verified: Not executed.
  Bucket: `other`. 'other' fits: a wrong message, nothing lost.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix spec+code`. Rules to change: R-WBB7X.
- Completion criteria: Treat not-found on the original's removal as success on every host, and add that exception to the
  rule. About 40 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## forged-launch-yolo-test-already-yolo.md

- Outcome: `fix code`
- Assessment: On a machine set to ask before agents skip permission checks, an agent must not be able to copy a session
  that claims to be careful but whose command skips the checks. The main test for this uses an example that already
  openly counts as skipping them, so it would still pass if the disguise check were removed. The protection works today,
  and two other tests cover it for Codex. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  yolo_guard.rs:360-404: the forged launch reuses the uncompiled selection with `permissions: None`. launch.rs:695-705
  (`stored_permission`) reads a missing permission as YOLO, and
  `old_no_flag_launches_and_their_copies_require_confirmation` in the same file pins that. So
  `launch.yolo() == Some(false)` in `check_agent_wrapper` already refuses it, and the `recompose` comparison after it is
  never evaluated. The asserted text is the same for both refusals.
  `a_guarded_codex_copy_needs_current_start_and_resume_commands` (same file) does reach the comparison: it asserts
  `copy.yolo() == Some(false)` first. The finding is right as written. Not verified: Not run;
  `agent_clone_checks_forged_source_before_trust_normalization` was found only as a citation and not read. Bucket:
  `other`. `other` is right: only a test is weak, and the shipped check works.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Take the forged launch's choices from the composed launch, and assert first that the forged
  launch counts as non-YOLO. About 8 lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## late-refusal-log-keeps-line-breaks.md

- Outcome: `fix code`
- Assessment: If a remote computer refuses a request after Farhelm has stopped waiting, its text is written to the log
  with line breaks intact. A hostile computer could make the log appear to contain messages Farhelm never wrote.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/sessions.rs
  ~4075-4100 (log_late_failure) logs the reply text through log_excerpt, which shortens but does not escape. The logging
  library in Cargo.lock (tracing-subscriber 0.3.23) escapes ESC and other control characters but passes line breaks; I
  read its escaping source. An escaping helper already exists (manager.rs:828, peer_text). R-BN9KY treats remote
  supervisor messages as untrusted. Not verified: Not executed. Bucket: `other`. 'other' fits: it affects only how
  trustworthy the log is; nothing is executed or exposed.
- Decision: One question settled 16 findings: "Should Farhelm close the remaining gaps where something of yours is lost,
  exposed, left running or left billing?" The maintainer chose "Close them all, and remember which key each sandbox
  belongs to" on 2026-12-24: “Not found” counts as deleted only under a key that is known to reach the sandbox, build or
  snapshot. Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and
  asks first. If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money. The size is a rough guess. For this finding that means `fix code`.
- Completion criteria: Pass the reply through the existing escaping helper before logging it. About 12 lines, tests
  included.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## workspace-trust-default-tests-check-retired-field.md

- Outcome: `fix code`
- Assessment: The tests claim to prove that an agent's choice to trust a folder is not remembered as the user's own.
  They look at a value that is always empty, so a mistake there could go unnoticed. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/sessions_tests.rs ~1961 and ~4811 assert
  that remembered_workspace_trust differs from a value. The field is always empty (store.rs:7134) and is left out of
  what the app receives (the protocol's ui_channel.rs ~892-900), so those assertions cannot fail. The permission
  assertions beside them do test live behavior. Bucket: `other`. 'other' fits: test only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Check the setting that now stores the trust choice, or delete the two dead assertions. About 15
  lines, tests included.
- Execution: planned in `plans/queue/tests-agent-requests.md`

## late-stop-drops-unclosed-tab-notice.md

- Outcome: `fix spec+code`
- Assessment: A user stops a session together with its tabs on a slow computer, and Farhelm reports a timeout. If the
  Stop then succeeds but one tab could not be closed, the user is never told which one, and the log does not say either.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. In crates/farhelm-helm/src/sessions.rs,
  log_late_failure returns at once for a successful late reply, so the notice inside it is dropped. The comment on the
  wait limit (~3897) says such a notice 'reaches only the log', which is untrue. Delete and Replace keep their late
  notice (~4299, retain_late_checkout_notice). R-PHXYW promises that the reply names the failed tabs and that the client
  shows the notice. Not verified: Not executed. Bucket: `other`. 'other' fits: a tab left running is visible in the app.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix spec+code`. In their feedback on the council's
  opinion, which doesn't change the scope, they added: "The only reason not to fix any such things would be a
  rarity/consequence versus extreme complexity tradeoff." Rules to change: R-068V0.
- Completion criteria: Shapes: (a) deliver the late notice to the notifications bell as Delete does (~60 lines, extends
  R-068V0); (b) only write it to the log, as the comment claims (~20 lines). About 60 lines, tests included. The rule
  states the behavior.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## keyed-retry-rule-promises-too-much.md

- Outcome: `fix spec`
- Assessment: A reader would believe that repeating any create request always finds the original session, even after
  settings have changed. For ordinary sessions a repeat can be refused or resolved with the new settings first, so a
  script author could rely on something that does not hold. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. crates/farhelm-helm/src/sessions/CONTRACT.md:349 (R-58387) says every keyed retry reconciles
  before reading configuration. In crates/farhelm-helm/src/sessions.rs only managed checkouts do that first (~2600); an
  ordinary create compiles its launch before the supervisor sees the key (~1900). R-9XRNS, R-WS66A, R-WAKXR and R-ND66R
  describe the narrower behavior. The rule's second half fails too: the request identity is computed only at 1361 and
  1897, neither for Replace, although its comment (1379-1382) says replacement wraps it. The app sends no key (R-2DHS2,
  R-B403W). Bucket: `other`. 'other' fits: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-58387.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Limit the
  rule to managed checkouts, drop the replacement identity sentence, and correct the comment. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## custom-permission-clears-default-untested.md

- Outcome: `fix code`
- Assessment: After a launch with custom permissions, Farhelm should not go on suggesting the permission mode used
  before it. The test starts with nothing remembered, so if Farhelm wrongly kept an old mode, such as running without
  asking, nobody would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. In
  crates/farhelm-helm/src/store.rs ~13750-13803 the remembered value is already empty after the preceding step when the
  custom launch is recorded, and the test then checks that it is empty. The read also filters out custom, so the check
  passes either way. The production code (record_launch_history ~236-240 and 309-318) does clear it. Bucket: `other`.
  'other' fits: the product behaves correctly today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Record a launch with a remembered mode first and check that it is remembered, then record the
  custom launch. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## host-edit-groups-and-mutes-untested.md

- Outcome: `fix code`
- Assessment: Farhelm promises that a user's session groups and mutes stay in place when a computer's address is
  changed. The test named for that promise checks neither, so a later change could silently drop them. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. R-JM5AR promises both and cites only
  viewer_state_is_paired_and_follows_only_the_entry_lifetime (crates/farhelm-helm/src/store.rs ~18399-18540). I read
  that test to its end: it covers seen marks, pins and notification marks, and has no group or mute. Not verified: I did
  not search every other test for this coverage; that part rests on the reviewer. Bucket: `other`. 'other' fits: test
  only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a group membership and a mute to the existing test and check them after the edit and after
  removal. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## agent-creates-evict-recent-setups.md

- Outcome: `fix spec+code`
- Assessment: The New session dialog offers the user's recent setups. If agents start many sessions, those are not
  listed there, but they still use up the space, so the user's own recent setups disappear. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. In crates/farhelm-helm/src/sessions.rs, record_created_history
  skips agent creates only when they start a new environment. In store.rs ~11060-11205 every other create takes a place
  in a shared window of 100, and recent setups outside that window are deleted. The folder history also makes no
  distinction by origin. R-0S4WZ says that anything an agent creates does not qualify, while R-6AHDZ describes the
  shared window on purpose, so the two pull apart. Not verified: How often agents start enough sessions for the user's
  setups to fall out. Not executed. Bucket: `other`. Top of 'other': plausible for heavy agent use, but only a
  convenience list is lost.
- Decision: One question settled 21 findings: "Should Farhelm always use what you typed or chose last, and never take it
  away?" The maintainer chose "Fix them all" on 2026-12-24: Your last choice wins, Launch waits for or includes what you
  see being filled in, and focus and typed text stay where they are. For this finding that means `fix spec+code`. Rules
  to change: R-6AHDZ.
- Completion criteria: Shapes: (a) keep the newest 100 recent setups by their own count and use the shared window only
  to recognize repeats (~70 lines); (b) say in the rule that agent sessions use up the window. About 70 lines, tests
  included. The rule states the behavior.
- Execution: planned in `plans/queue/replies-match-session-changes.md`

## malformed-local-row-test-hits-unique-index.md

- Outcome: `fix code`
- Assessment: The test is meant to prove that the database refuses an address on the user's own computer's entry. It is
  refused only because a second such entry is not allowed, so losing the intended protection could go unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. In crates/farhelm-helm/src/store.rs
  ~23245-23260 the test inserts a second local row with a destination and only expects some error. A fresh store already
  has its local row (ensure_local_row, 6288), and the unique index hosts_one_local_row (3679) refuses another one
  whatever its shape. The other half, an ssh row without a destination, does test the intended constraint. Not verified:
  Not executed. Bucket: `other`. 'other' fits: test only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Set a destination on the existing local row with an update and expect that to be refused. About 5
  lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## aliased-host-add-refused-for-destination.md

- Outcome: `fix code`
- Assessment: You add an SSH host and give it its own name. If another host's name happens to equal the new host's
  address, the add runs its checks and then fails at the end, although the two would never look alike in the list. You
  must rename the other host first. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/store.rs:8826 (the finding said 8831) calls alias_collision for the destination
  unconditionally. Retargeting does so only when the host has no alias (store.rs:9178-9182, test at 24404).
  new_entry_conflict (store.rs:2828-2872) does not compare the destination with aliases, so the refusal comes only at
  registration in provisioning/service.rs (about 1593), after the earlier checks at 1237 and 1781. Tests at 24534, 24596
  and 24835 do not cover a new row with an alias. Bucket: `other`. Other fits.
- Decision: One question settled 26 findings: "Should adding, updating, removing and resuming a host work from the
  host's real state, and never leave you stuck?" The maintainer chose "Fix all, and let a container host's address
  change" on 2026-12-24: Includes a clearly worded “Forget this host” for a machine that is gone, which also drops
  Farhelm's record of the containers and images there. If the machine only got a new address, you can enter it, and
  Farhelm accepts it once it has confirmed the same machine and account. Nobody has worked out the size of that last
  part. For this finding that means `fix code`.
- Completion criteria: Run the check only when the new host has no name of its own, and run it up front for unnamed
  ones. The smaller shape changes only the condition at registration. About 50 lines, tests included.
- Execution: planned in `plans/queue/ssh-sign-in-completes.md`

## record-before-delete-tests-miss-order.md

- Outcome: `fix code`
- Assessment: Farhelm writes down which Tensorlake items it still has to clean up before it deletes anything. If that
  order were reversed, a crash could leave billed items nobody tracks, and some tests meant to catch this would still
  pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/tensorlake/build_tests.rs:961-988 checks only the order of API calls. hosts_tests.rs:700 and
  build_tests.rs:2037 fail the snapshot listing, which comes after both the save and the terminate. The refusal branch
  in hosts.rs (about 660-672) is untested. Corrected in scope: the prepared path is covered by
  verify_prepared_retirement (build_tests.rs:46-48), and the lifecycle path has a trigger test (hosts_tests.rs:2261).
  R-2665F, R-9FJHP, R-9JRSS and R-0JKHE name these tests. Bucket: `other`. Other fits; the current code is in the right
  order.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Check the stored record inside the fake's delete call, and add a case where the record cannot be
  written and nothing may be terminated. About 50 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## one-failed-poll-aborts-sandbox-start.md

- Outcome: `fix code`
- Assessment: You start a session in a new Tensorlake sandbox. While Farhelm waits for it to start, a single failed
  status request ends the wait, deletes the sandbox and reports that the session was not launched. You have to start
  over. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/tensorlake/hosts.rs:531 returns on the first get_sandbox error inside a loop meant to last 900
  seconds. finish_session_launch (provisioning/tensorlake_add.rs, about 1300-1350) then deletes the sandbox and reports
  "Not launched." The HTTP client never retries (http.rs:132). R-1T7K3 covers single requests only. No user work exists
  in the sandbox yet. Not verified: How often a status request fails in practice. Bucket: `other`. Other is acceptable.
  Its sibling one-failed-poll-discards-snapshot-build.md is placed higher; decide them together.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Keep polling through network, rate-limit and server errors until the deadline, and stop at once
  on a bad key or a missing sandbox. One shared helper could serve the resume and snapshot waits too. About 50 lines,
  tests included. Use one shared helper that tolerates a failed poll. (With
  `one-failed-poll-discards-snapshot-build.md`, `one-failed-poll-reports-resume-failed.md`.)
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## failed-sandbox-launch-names-deleted-host.md

- Outcome: `fix code`
- Assessment: You start a session in a new Tensorlake sandbox and it fails to start. Farhelm removes the sandbox, but
  the message tells you to delete the host, resume it or run setup again. There is no such host any more; you only need
  to launch again. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/tensorlake/hosts.rs:534 ("Delete this host and add a new one"), 535 ("resume it and run setup
  again") and about 549 ("run setup again") are used for session sandboxes too. Only the suspending arm (539-540) tells
  them apart. finish_session_launch (provisioning/tensorlake_add.rs, about 1300-1350) removes the host and then prints
  "Not launched." followed by that text. Not verified: How often Tensorlake fails to start a sandbox. Bucket: `other`.
  Other fits.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Choose the advice by whether the sandbox belongs to a session, in every arm of the wait. About 30
  lines, tests included.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## leftover-cleanup-error-names-missing-host.md

- Outcome: `fix code`
- Assessment: In Settings you clean up a leftover Tensorlake sandbox and it fails. The message says to remove the host
  again and that it stays in the list, but this sandbox has no host. The button that helps is Retry cleanup. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm-helm/src/tensorlake/orphans.rs
  (about 292) calls hosts::wait_until_terminated (hosts.rs:737-777), whose messages, including api_failure at about 788,
  are written for removing a host. The text is stored as the row's failure reason. The row does offer Retry cleanup
  (R-M4MM3), and R-0GZCQ asks for an error the user can act on. Bucket: `other`. Other fits.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Let the caller supply the advice, or make the shared wait return a neutral error that each caller
  completes. About 25 lines, tests included.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## one-failed-poll-reports-resume-failed.md

- Outcome: `fix code`
- Assessment: You resume a suspended Tensorlake host, or open a session that wakes one. Tensorlake accepts the request,
  but one failed status check makes Farhelm say it could not resume, and a launch waiting for it fails. The host may
  come up moments later. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The transition
  loop in crates/farhelm-helm/src/tensorlake/lifecycle.rs returns on the first get_sandbox error after the change was
  accepted, and reports "Tensorlake could not resume this host". A waiting launch then fails
  (crates/gui/farhelm-gui/src/launcher/launch/wake.rs, about 254 and 305-311). R-EKMKD says it "waits at most 120
  seconds for running"; R-GF62C covers attribution only. Not verified: How often a status request fails in practice.
  Bucket: `other`. Other is acceptable. Decide it with one-failed-poll-aborts-sandbox-start.md and
  one-failed-poll-discards-snapshot-build.md.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Keep polling through temporary errors until the deadline, with the same helper as the sandbox
  start wait. About 40 lines, tests included. Use one shared helper that tolerates a failed poll. (With
  `one-failed-poll-aborts-sandbox-start.md`, `one-failed-poll-discards-snapshot-build.md`.)
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## recipe-delete-create-wait-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: Deleting a recipe should wait for a sandbox that is still being created, so nothing billed is left behind.
  The test checks too early and would pass even if deletion did not wait. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. crates/farhelm-helm/src/tensorlake/prepared_tests.rs, about 561-612: the test
  asserts that the deletion is unfinished right at the cancel signal, before it could have finished either way. The fake
  has already committed the sandbox and the pending mark is stored, so recovery by name satisfies the remaining checks.
  R-301NF names this test. Not verified: Concluded from reading; I did not break the code and run the test. Bucket:
  `other`. Other fits.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Let the deletion run as far as it can while the create is held, then assert that it is unfinished
  and has made no further calls. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-store.md`

## permanent-setup-failure-says-run-again.md

- Outcome: `fix code`
- Assessment: Setting up a cloud sandbox fails for a reason that won't go away, for example because the sandbox was
  deleted. The message tells you to delete the host and add a new one, and in the same sentence to run setup again. If
  you run it again, it fails the same way. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1238 appends "; run setup again to continue" to every error.
  The errors for a name collision and a terminated sandbox in tensorlake/hosts.rs already say to delete the host. A
  recorded sandbox that is gone gives only "Tensorlake has no such sandbox or snapshot (HTTP 404)" (tensorlake/api.rs)
  plus the wrong advice. Others already end with "run setup again" (hosts.rs:493, 554, 565), so it appears twice. The
  test (about 2362) checks fragments only. Relevant rules: R-37D2V, R-0GZCQ, R-10Y8Q. Bucket: `other`. `other` is right:
  a wrong instruction, nothing lost.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Let each error carry its own next step, add the general advice only when there is none, and tell
  the user to delete the host when its sandbox is gone. About 60 lines, tests included.
- Execution: planned in `plans/queue/replaced-key-keeps-sandboxes.md`

## host-flush-deadline-wakeup-untested.md

- Outcome: `fix code`
- Assessment: When a connection to a session's background process stalls while closing, Farhelm drops it after a time
  limit. If a later change stopped the process from waking up for that limit, the stalled connection could linger and no
  test would notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The wakeup
  calculation is at crates/terminal-host/src/host.rs:426-429 and, in the agent host, host.rs:550-554. Tests that cover
  the deadline force it to the current time (terminal host 4060 and 4574, agent host 4883 and 5023). The wakeup tests
  (terminal host 3113, agent host 3511) check only the greeting deadline and the accept pause. Bucket: `other`. The
  bucket fits, the code is right today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: In each of the two existing wakeup tests, add a client with a known flush deadline and assert the
  computed wait does not pass it. About 25 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## typing-test-passes-on-terminal-echo.md

- Outcome: `fix code`
- Assessment: A test is meant to show that what you type reaches the running program. The terminal repeats typed text by
  itself, so the test would pass even if the program never got it. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. crates/terminal-host/tests/host_lifecycle.rs:58-85 runs /bin/cat with terminal echo on and
  looks for the typed text. Delivery is covered elsewhere: a_new_client_starts_from_the_accepted_snapshot (:449, echo
  off), a_resize_reaches_the_program_and_the_stream, and the short-input test in host_process.rs. Bucket: `other`. The
  bucket fits, low value because of the other coverage.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Turn echo off before starting cat and wait for a ready line before typing. About 8 lines, tests
  included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## terminal-host-spec-read-limit-off-by-one.md

- Outcome: `fix spec`
- Assessment: Someone reading how a session's background process starts is told it reads one byte less than it really
  does. They could write a wrong check or wrongly report a bug. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. crates/terminal-host/SPEC.md:55-56 says 'at most MAX_SPEC + 4 bytes', and the comment at
  protocol.rs:36-38 agrees. spawn.rs:52-61 reads one byte beyond the limit to detect oversize input. The agent host's
  rule R-B3W16 already states + 5. Bucket: `other`. The bucket fits, text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Correct the
  sentence in the terminal host's SPEC.md and the comment to say it reads one more byte to detect oversize input. No
  code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## terminal-host-decoder-limits-untested.md

- Outcome: `fix code`
- Assessment: A session's background process refuses oversized messages. If a later change dropped one of those limits,
  no test would notice, and processes already running would keep the mistake after an update. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The limits are in crates/terminal-host/src/protocol.rs:145,
  539-541, 568 and 770-775. No decoder test uses the tag or dimension maximums; spec_bounds.rs:81-85 and 147-151 cover
  the start description and journal_model.rs:755 and 1036 the journal. protocol_codec.rs:579 and :670 cover other
  invalid values. The agent host has matching cases (its protocol_codec.rs:829 onward, 906-915, 1154-1161). Bucket:
  `other`. The bucket fits, the limits work today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Port the agent host's boundary cases for each limit. Alternative: add only the tag and dimension
  cases to the existing invalid-message tables, about 30 lines. About 70 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## agent-input-order-tests-use-one-letter.md

- Outcome: `fix code`
- Assessment: When you send an agent a very long message, it is delivered in pieces. The automated checks use one
  repeated letter, so a mistake that repeated, skipped or swapped parts of equal length could go unnoticed and the agent
  would get garbled text. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/agent-host/src/host.rs about 2795-2850 sends 1 MiB of `f`; tests/host_lifecycle.rs:119-165 sends 256 KiB of
  `f`; the other partial-write tests (from 2873, the stuck-input tests and fill_the_pipe) use a single repeated byte
  too. A wrong resume offset in write_input (`&segment.data[segment.written..]`) that keeps the length right would pass
  all of them. No current defect was found in the shipped code. Bucket: `other`. `other` is right: no shipped defect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Fill the large messages with bytes that depend on their position. The lifecycle test compares
  text, so its filler must stay valid text. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## agent-input-budget-across-takeover-untested.md

- Outcome: `fix code`
- Assessment: Farhelm limits how much unsent text may pile up for a stuck agent, and the limit should still hold after
  Farhelm reconnects. No check covers that, so a mistake that resets the limit on each reconnect could go unnoticed and
  use ever more memory. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/agent-host/src/host.rs: the docstring at about 2782 says the newcomer `sees its room under the bound`, but the
  second client in that test never sends input. The tests of the bound (3936, 4002, 4527, 4595) each fill it from one
  connection. The shipped check is host-wide and right today (1177). Bucket: `other`. `other` is right: no shipped
  defect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test in which one client fills most of the budget, a second takes over, and its input is
  accepted only up to what is left. About 50 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## agent-host-group-hangup-untested.md

- Outcome: `fix code`
- Assessment: When an agent session ends, the programs the agent started alongside itself should be told to stop too.
  The checks only cover the agent itself, so a mistake that leaves its helpers running on your machine could go
  unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/agent-host/src/host.rs:368-378 (hang_up signals the group). In tests/host_lifecycle.rs,
  ending_the_host_hangs_up_the_child (about 996) has a group of one, and
  the_exit_is_reported_while_a_descendant_holds_the_pipes (394) never checks the helper after the host ends. The crate's
  TESTING.md:93 and 106-111 exclude the related mutants and say `Whether the tests would catch them is not known`.
  Bucket: `other`. `other` is right: no shipped defect.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test with a background process in the agent's group, and one where the agent has already
  exited but a helper survives. About 90 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## agent-host-sweep-test-races-process-exit.md

- Outcome: `fix code`
- Assessment: Farhelm users are not affected. A test of the cleanup that ends leftover agent processes checks that the
  process is gone a moment too early, so on a busy machine a maintainer could see a failure although nothing is wrong.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm/tests/agent_host_entry.rs:304-319 asserts !exists(pid) right after stop_hosts_within. stop_host
  (crates/farhelm-teststate/src/hosts.rs:184-211) returns Ended once the socket file is gone and never looks at the
  process. Host::run (crates/agent-host/src/host.rs:344-352) removes the socket and only then returns, so the process
  still has to exit. exists() (68-79) treats a zombie as gone and spends a few milliseconds in `ps`, which makes a
  failure unlikely. The test's doc claims the process is gone on return, which R-B7SE2 doesn't promise. Not in FLAKES.md
  or known-flakes.txt. Not verified: No failure was observed; whether load ever widens the window enough is unknown.
  Bucket: `other`. other is right: maintainer time only.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Poll for the process's end for a bounded time, as the agent host's own lifecycle tests do, and
  correct the test's description. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## stale-installer-lock-cleanup-untested.md

- Outcome: `fix code`
- Assessment: An install that is killed leaves a hidden lock folder behind, and the next one removes it. If a change
  broke that, every later install or update would refuse until you deleted the hidden folder yourself, and the tests
  that claim to cover it could still pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  installation/install/tests.rs:861-882 (locks_held_by_others_refuse_before_anything_changes) promises in its doc that a
  leftover lock folder is cleared, but its body checks only a held lock and an unmarked folder. The unit test in
  installation/mod.rs:893-919 covers the marked case only inside 'if marked == Some(true)', and mark() errors are
  ignored (about line 327). R-3WG6J and R-1172X cite the first test. The code reads right. Not verified: The installer's
  shell tests were not read in full; the finding's search of them was not repeated beyond the folder's name. Bucket:
  `other`. other is right for a test gap.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: In the install test, take the folder, abandon it, check that it is marked, then install and check
  that the folder is gone. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## installer-trash-folder-cleanup-untested.md

- Outcome: `fix code`
- Assessment: An update that is killed at the wrong moment leaves an old copy of Farhelm in a hidden folder, and the
  next install deletes it. If that stopped working, hidden copies would pile up and take disk space, and no test would
  notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  installation/install/tests.rs:725-758 (cleanup_touches_only_this_modules_own_leftovers) creates two trash folders that
  must stay, and only a staging folder that must go. The stopped-update test has no stop between moving a version into
  the trash and deleting it (prune in install.rs, about 931-945). A search finds no other test that uses the installer's
  trash prefix. The rule for version folders (install.rs:1243) reads right. Bucket: `other`. other is right for a test
  gap.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add one trash folder of the right name with a version folder in it, and assert that it is gone.
  About 8 lines, tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## installer-recovery-order-rules-contradict.md

- Outcome: `fix spec`
- Assessment: If an install is killed, the next one first puts back an app that was set aside. One written rule says
  that happens first, another says it happens later. A maintainer who followed the wrong one could make the installer
  miss the set-aside app and treat Farhelm as not installed. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. R-7G5AM (installation/INTERNALS.md) writes the ownership record 'before anything else' and lists
  the 'staging and trash folders beside the app' under step 2; the module docs of install.rs repeat that (item 2),
  although their last paragraph says that recovery precedes inspection. The code clears those folders first in
  Context::run, and the comment in update() says that they 'went before inspection'. R-3BARK agrees with the code.
  Bucket: `other`. other is right.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-7G5AM.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Take the
  folders beside the app out of step 2 in R-7G5AM and in the module docs, and say that they are cleared before the
  installation is inspected. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## installer-follows-linked-applications-folder.md

- Outcome: `fix spec`
- Assessment: You made the Applications folder in your home folder a link to another disk. The installer installs
  through the link, which is probably what you want, but the written rule says that it never does. Someone could 'fix'
  the installer to match and lock you out. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  installation/mod.rs, lock_installation, opens the folder by path with RDONLY, DIRECTORY and CLOEXEC and no NOFOLLOW;
  scripts/install.sh:1160-1172 only runs mkdir -p on it. R-792JG: 'opens `~/Applications`, the app and its folders
  without following links'. The docs of dirs.rs say that every open refuses a link, which is true of that file's own
  opens. Every caller locks through the same function, so all of them lock the folder the link leads to. Bucket:
  `other`. other is right: no harm found.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-792JG.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in
  R-792JG that ~/Applications itself may be a link the user made, and that everything below it is opened without
  following links. The other shape, refusing the link, would lock out people who use one. No code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## version-lock-busy-retry-untested.md

- Outcome: `fix code`
- Assessment: When you open a terminal while an old program version is being cleaned up, Farhelm should try again rather
  than fail. That works today, but a change that broke the retry would go unnoticed because the test only covers a
  version that is already gone. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. run_helper
  (crates/farhelm-supervisor/src/version_lock.rs ~296-314) maps both Gone and Busy to the retry exit code.
  the_helper_asks_for_a_retry_when_the_version_is_gone (~426-438) documents both cases but only renames the version
  away. R-7340V cites this test for "still exclusively held". Correction:
  an_exclusive_holder_makes_a_bounded_wait_report_busy already covers detecting Busy, so only the helper's mapping of it
  is untested. Bucket: `other`. `other` is right: a test gap with correct product behavior.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a case that holds the lock exclusively and expects the retry code. The helper uses a fixed
  wait, so either accept that wait in the test or pass the wait in. Alternative: narrow the test's comment and the
  citation. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## uninstall-refusal-says-incomplete.md

- Outcome: `fix code`
- Assessment: Someone uninstalls Farhelm on a Mac while a program still runs from an older kept version. Uninstall
  correctly refuses and removes nothing, but the same output also says the uninstall is incomplete and explains what to
  do with what remains. The user can't tell whether part of the app is already gone. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. crates/farhelm/src/uninstall.rs:187-203 appends the 'Uninstall is
  incomplete' text for every error of remove_app_locked. That function (230-257) can fail before any removal:
  hold_versions (264-325, whose texts say 'nothing was removed'), opening Contents, and mark_removing. Refusals raised
  in lock_and_recheck leave through `?` at 181 and print no such text, so the same kind of refusal reads differently.
  The test a_version_in_use_refuses_naming_it_and_removes_nothing (660) passes a throwaway output buffer and can't see
  it. Bucket: `other`. other is right: contradictory text beside a safe refusal.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Have the removal say whether it had started (or take the version locks before the block whose
  failure is reported as incomplete), and print the 'incomplete' text only once it had. Best done together with
  failed-uninstall-advises-opening-deleted-app.md, which needs the same boundary. About 40 lines, tests included. Fix
  these together. (With `failed-uninstall-advises-opening-deleted-app.md`.)
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## uninstall-lsof-command-escapes-accents.md

- Outcome: `fix code`
- Assessment: Someone whose Mac home folder or data folder has an accented or non-English letter in its path tries to
  uninstall while something still uses Farhelm. Uninstall refuses and prints a command that should show what to quit.
  Pasted into a terminal, that command looks for a file that doesn't exist, so they don't learn what is in the way.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. uninstall.rs:266-273 and
  uninstall/locks.rs:325-333 print `lsof` with path_text. path_text (uninstall/ownership.rs:411-424) double-quotes the
  path and writes every byte outside printable ASCII as a literal \xNN, which a shell leaves unchanged inside double
  quotes. InstallLock::acquire (locks.rs:97-117) already uses farhelm_proto::text::shell_quote and notes that
  'Diagnostic byte escapes are not shell arguments'. The test at uninstall.rs:680 pins the wrong form with an ASCII
  path. R-4MRGE trusts paths not to hold characters a shell interprets; an accented letter is not one, so it is no
  cover. Not verified: The shell behavior is standard quoting; it was not run. Bucket: `other`. other is right: a broken
  hint in a safe refusal. What settles it: R-697Z8 (CONTRACT/install-local.md): a version in use refuses 'naming the
  version and an `lsof` command on its program that shows what holds it'. R-5P1FX: 'The `lsof` command shows which
  process holds the lock.' The fallback is decided too: the outcome displayed-recovery-paths-shell-quoting.md quotes the
  paths and 'prints only the path, without a command, when it cannot be quoted safely'.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Print both commands with the existing shell quoting helper, give no command when the path holds
  control characters, as the stale-lock advice does, and give the test a path with an accent. About 45 lines, tests
  included. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`,
  the queue removal or the changelog fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## linux-uninstall-ownership-tests-too-loose.md

- Outcome: `fix code`
- Assessment: Uninstall on Linux must only delete the user's own ordinary files, and must reject a damaged record. The
  checks work today. If one of them were lost in a later change, four tests that claim to guard them could still pass.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm/src/uninstall/ownership.rs. (1) symlink_and_nonregular_paths_refuse (597-618): the second half asserts
  only is_err(); current_exe canonicalizes to `outside` and fails the basename check at 117-123 before any payload
  check. (2) nonregular_record_and_payload_refuse_without_reading (664-690) loops over [FLAT_RECORD] only. (3)
  malformed_truncated_and_oversized_records_refuse (541-550): the oversized record has no NUL, so the layout check would
  refuse it even without the size checks. (4) foreign_uid_classifier_refuses_a_real_record (618-634) makes every file
  foreign and matches only 'effective user', which the payload check also says. A payload FIFO, folder or symlink is
  reachable only as a replacement during inspection, since the payload is the canonicalized running program. Not
  verified: No mutation was run. Bucket: `other`. other is right: test gap over correct code.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert the refusal's reason and path, give the size test an otherwise well-formed record past the
  limit, mark one file as foreign, and check the payload's type directly through the payload check. About 45 lines,
  tests included.
- Execution: planned in `plans/queue/tests-installer-and-app.md`

## uninstall-stops-supervisor-before-noticing-app.md

- Outcome: `fix spec`
- Assessment: Someone opened Farhelm on a Mac from a terminal with a special data folder, then runs uninstall from
  another terminal. Uninstall stops the background service of the usual data folder, then notices the app is open and
  gives up. Sessions there keep running without that service until Farhelm is opened normally again, and the message
  says so. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. lock_and_recheck
  (uninstall.rs:356-446) takes only the helm locks of the shell-selected and default folders (runtime_state_dirs,
  455-462), stops the planned supervisors at 430, and tests version locks only later in hold_versions. desktop_state_dir
  (crates/farhelm-desktop/src/bundle.rs:6-11) honors FARHELM_DESKTOP_STATE_DIR and XDG_STATE_HOME, so an open app can
  hold another folder's lock while holding its version lock (bundle.rs:313, 425). Route 1 needs an installed app started
  with one of those variables and a still-running supervisor recorded in a folder uninstall does check. Route 2 (an app
  just starting) is a short window: the app drops its lock before its embedded helm retakes it
  (crates/farhelm-desktop/src/lib.rs:629, 699). after_stop does disclose the stop. Bucket: `other`. other is right:
  disclosed, no session ends, and opening Farhelm recovers.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-VXAVN, R-VNP95.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Narrow the
  two rules to what is checked: an open app is recognized by the lock of the two data folders that uninstall knows. No
  code change.
- Execution: planned in `plans/queue/rules-hosts-and-app.md`

## failed-uninstall-advises-opening-deleted-app.md

- Outcome: `fix code`
- Assessment: Someone uninstalls Farhelm on a Mac and the removal fails partway, for example on a locked file. The
  output says opening Farhelm will bring its background service back, but the app's own program may already be deleted.
  The other advice printed beside it, to fix the problem and run uninstall again, does work. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. uninstall.rs:184-185 wraps every remove_app_locked error in
  after_stop (580-589), including errors from removal::remove_app_held that come after files were deleted.
  app.rs:266-283 puts farhelm-desktop among the early pieces, before the icon, Resources, Info.plist and all late
  pieces, so a later failure leaves no app program. R-TN1R7 asks for the sentence only on 'A refusal after the
  supervisor stop'. The existing tests cover the refusal and the partial removal separately (1520, 720), never together.
  Bucket: `other`. other is right: wrong advice beside correct advice.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Keep the 'opening Farhelm starts it again' half only for errors raised before removal began.
  After that, say the background service was stopped and that finishing the uninstall or reinstalling is the way on.
  Same boundary as uninstall-refusal-says-incomplete.md. About 25 lines, tests included. Fix these together. (With
  `uninstall-refusal-says-incomplete.md`.)
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## uninstall-omits-retained-data-locations.md

- Outcome: `fix code`
- Assessment: After uninstalling, Farhelm says only that user data was kept, not where. On a Mac whose terminal uses a
  custom data location, the plan shown beforehand names only that folder, although the app opened normally keeps its
  data in the default one, which also stays. Someone who wants to delete everything can miss it. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. uninstall.rs:205 prints only 'Farhelm uninstalled. User data
  was retained.' The preview (152) prints one 'retain data under' line, for the shell-selected folder, though
  runtime_state_dirs (455-462) adds the default folder on macOS. R-S2GM6's detail says 'Completion names the retained
  data locations'. The test it cites (scripts/test-uninstall.py:234-250) never looks for the location in the output. The
  missing location on completion affects every uninstall; the incomplete preview affects only a shell with a custom data
  location. Bucket: `other`. other is right: information only, nothing is lost.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Name each kept data folder that exists, in both the plan and the final message, and check it in
  the uninstall tests. Whether to also mention checkout folders is a small choice; the plan already says other custom
  locations are untouched. About 35 lines, tests included.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## uninstall-refusal-hides-stopped-supervisor.md

- Outcome: `fix code`
- Assessment: On a Mac where Farhelm was opened with two different data folders, two background services can be running.
  Uninstall can stop the first, fail to stop the second, and report only that nothing was removed. The user isn't told
  that the first folder's sessions have no service until Farhelm is opened for it again. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. stop_app_supervisors (uninstall.rs:536-578) keeps `stopped` in a
  local and returns bare errors from the loop (record unreadable, stop unconfirmed, StillRunning, StillExiting).
  lock_and_recheck propagates it with `?` at 430 and applies after_stop only to the lock error at 431-433. The pair of
  supervisors is a supported case: the_apps_own_supervisor_is_stopped_and_the_uninstall_proceeds (1290) covers both
  stopping. No test covers the second stop failing. Bucket: `other`. other is right: only the message is incomplete.
  What settles it: R-TN1R7 (crates/farhelm/src/uninstall/CONTRACT.md): 'A refusal after the supervisor stop says the
  supervisor was stopped and that opening Farhelm starts it again.'.
- Decision: Recorded without asking on 2026-12-24, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": the text quoted above states the required behavior, and main contradicts it.
- Completion criteria: Apply the existing 'had already stopped' sentence to errors in the stop loop once one service was
  stopped, with a test in which the second one ignores the stop. About 45 lines, tests included. Size gate: if the diff
  goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog
  fragment), execution blocks and brings the item back to the maintainer.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## linux-uninstall-advises-refused-installer.md

- Outcome: `fix code`
- Assessment: Someone runs Farhelm's uninstall command on a Linux machine, for example on a host the app set up. It
  safely refuses, but says to run the installer again, and the installer refuses to run on Linux. The user is left
  without a working next step. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Texts:
  uninstall/locks.rs:91-95, 106 and 116; repair_refusal, ownership.rs:190-195; the digest mismatch,
  ownership.rs:338-343. scripts/install.sh:714-724 exits with 'This installer only supports macOS for now.' before any
  change. Correction: the finding's route limit is too narrow. The app sets up Linux hosts with the program at
  ~/.local/lib/farhelm/farhelm (crates/farhelm-helm/src/provisioning/plan.rs:702) and no helm source writes the
  .farhelm-installation record, so running that program's uninstall reaches inspect_flat's 'it is missing; rerun the
  installer' refusal (ownership.rs:124-135) in a current build. The interrupted-install and digest cases still need an
  installer-made Linux install, which the current installer can't make. Not verified: Whether a saved copy of an old
  Linux-capable installer still finds current releases. Not run. Bucket: `other`. other is right: a safe refusal with
  unusable advice.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: On Linux, say instead that a host the app set up is uninstalled from that host's menu in the app,
  and otherwise give the by-hand steps: stop Farhelm, then delete the program and its record. Adjust the two tests that
  require 'rerun the installer' and the matching sentence in the install guide. About 45 lines, tests included.
- Execution: planned in `plans/queue/host-uninstall-is-complete.md`

## hello-helm-field-checks-untested.md

- Outcome: `fix code`
- Assessment: When Farhelm's parts connect, each refuses a greeting with badly formed or oversized ownership details. No
  test sends such details, so those refusals could be removed unnoticed. They work today, and nobody using Farhelm would
  see a difference. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. io.rs `read_hello`
  checks the helm id, tag, expected host identity, take-over revision, and the refusal's tag and owner revision.
  `handshake_refuses_over_long_hello_fields` has four cases (build_version, host_identity, auth.session_id, auth.token),
  always with `helm: None` and `helm_owner_refusal: None`; the accepting test does too. In io.rs the text "invalid helm
  id" and "invalid helm tag" occurs only in the code. The other uses of `expected_host_identity` found in tests carry
  valid values. R-GC02T names both tests as its enforcement. Not verified: Tests were not run. Bucket: `other`. `other`
  is right: only a test is missing.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a case per ownership field to the refusing test and one at-the-limit case to the accepting
  test. About 60 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## agent-open-url-request-unbounded.md

- Outcome: `fix code`
- Assessment: An agent, or a program it runs, asks Farhelm to open an absurdly long link of several megabytes. Instead
  of a refusal, the whole host briefly disconnects and every session on it has to reconnect. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. The supervisor accepts any link unchecked (handlers.rs:3943), with
  a comment that the helm owns link validation. The relay (agent_relay.rs around 326) builds the frame without a size
  check, and a write error ends the connection (connection.rs around 1034). The frame limit is 8 MiB
  (farhelm-proto/src/lib.rs:622). R-VNDSJ limits links to 4096 bytes, but only the helm checks it. Not verified: The
  disconnect was read from source, not run. Whether programs in container sessions can reach this was not established.
  Bucket: `other`. `other` fits: a short disconnect that recovers. It would be higher if sandboxed sessions were shown
  able to do it.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Refuse links over the existing 4096-byte limit in the supervisor before relaying them. Add a
  test. About 25 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## oversized-checkout-launch-drops-host-connection.md

- Outcome: `fix code`
- Assessment: You start an agent in a new GitHub checkout with more than a megabyte of text in its custom permission
  options. Instead of saying that this is too large, Farhelm drops its connection to that machine and every open
  terminal there, then reconnects. The sessions keep running. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. request_with_receiver queues a request without checking its size
  (crates/farhelm-helm/src/client.rs, ending near 3085). The writer treats any write error, including an oversized
  frame, as a lost connection (client.rs:1955-1972; Frame::encode refuses above 8 MiB). The reply direction does check
  (client.rs:1571). fresh_create_request_identity repeats the launch as an escaped string (sessions.rs:1389-1408). The
  supervisor would refuse such a create at 64 KiB (R-34SJ0) if it arrived. Not verified: The sizes at which it happens
  are the finding's arithmetic, not observed. Bucket: `other`. other is right: absurd input, and it recovers by itself.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Check the frame's size before registering any request and return an ordinary 'too large' refusal,
  which covers every request type. Or apply the shared 64 KiB check to every create. About 35 lines, tests included.
- Execution: planned in `plans/queue/host-commands-do-not-wait.md`

## upward-message-rule-omits-tunnels.md

- Outcome: `fix spec`
- Assessment: Nothing goes wrong for you. Two written lists say which messages a machine may send to the app on its own,
  and each leaves one out. Someone relying on them could mishandle the missing message. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. R-V4HZN (crates/SHARED/agent-relay.md:22, 145-150) doesn't list
  TcpTunnelAccepted, which crates/farhelm-supervisor/src/service/tcp_relays.rs:184 sends and R-37Z8X describes. The
  module documentation at crates/farhelm-proto/src/lib.rs:291-295 omits SessionsChanged. Bucket: `other`. `other` is
  right: text only.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-V4HZN.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add the
  missing message to each list, or make the documentation point at the rule instead of repeating the list. No code
  change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## unknown-terminal-kind-test-lacks-stream.md

- Outcome: `fix code`
- Assessment: If a newer Farhelm asks an older one for a kind of terminal it doesn't know, the older one must refuse
  instead of opening the wrong terminal. The test for this passes only because its example lacks an unrelated field, so
  it would not notice the refusal being removed. The refusal works today. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. lib.rs `unknown_terminal_selector_kind_fails_decode` builds an attach message
  without `stream`, while its sibling at about 9520 includes `"stream": "grid"`. The test asserts only that decoding
  fails. A search for the test name in the spec files finds no citation. Not verified: Not run. That `stream` is
  required was read from its definition (lib.rs:4926-4929). Bucket: `other`. `other` is right: only a test is weak.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the missing field and check that the same message with a known terminal kind is accepted.
  About 12 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## environment-launch-wait-untested-for-create.md

- Outcome: `fix code`
- Assessment: An agent can create a session from a template that first builds a sandbox, which may take up to half an
  hour, and Farhelm waits that long. No test checks this for the ordinary create command. If the wait were lost, the
  agent would be told that the outcome is unknown while the sandbox was still being built. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. lib.rs `may_launch_environment` includes Create.
  `create_environment_has_its_own_tag_and_the_launch_wait` asserts it for CreateEnvironment and Clone only, although its
  text also names `create`. A search of all crates finds no assertion for Create. agent_relay.rs:725-726 adds
  `agent_environment_launch`, whose only other mentions are its definition and default in core.rs, so no test sets it.
  R-VG710 names this test plus review. Bucket: `other`. `other` is right: the behavior is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the ordinary create to the test's positive cases (about 15 lines). A relay test with a short
  wait is optional and adds about 50 more. About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-helm-connections.md`

## open-extensions-caps-untested.md

- Outcome: `fix code`
- Assessment: Settings limits how long the list of file types that Farhelm opens may be. Two of those limits could be
  removed without a test noticing. They work today, and an ordinary list never comes near them. Confirmed. Checked on
  main (`230cbcdb1`) by reading the code, not reproduced. open_extensions.rs `refuses_unmatchable_or_oversized_entries`
  uses one entry of MAX_TEXT_BYTES + 1 characters, which the per-entry limit refuses as well.
  `normalized_size_limit_round_trips` asserts that its raw input is within the text limit, so it covers only the check
  after normalizing. No test in the file builds more than 21 entries, so the limit on the number of types is untested
  too. Not verified: Tests in the helm and the app were not searched again. Bucket: `other`. `other` is right: only a
  test is weak.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Test a too-long text made only of commas, and lists of 32 and 33 short types. About 12 lines,
  tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## voice-shortcut-can-take-undo.md

- Outcome: `fix code`
- Assessment: In Settings, someone picks Command+Z for dictation. Farhelm refuses Copy and Paste for this but accepts
  Undo and Redo. From then on, pressing it in the prompt editor starts the microphone instead of undoing. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. voice.rs `RESERVED_VOICE_SHORTCUTS` has cmd-a,
  cmd-c, cmd-v and cmd-x, but no cmd-z, cmd-shift-z, ctrl-z or ctrl-y, and `VoiceShortcut::parse` accepts them by its
  grammar. The text field toolkit binds all four (gpui-base 1.1.0, input/base/state.rs:331-353). The Edit menu has Undo
  and Redo (desktop/menu.rs). actions.rs `voice_key_down` consumes the matching key. The expected set in
  `voice_reservations_cover_fixed_shortcuts_on_both_platforms` lacks them too. R-AM5N4 rejects "collisions with fixed
  Farhelm shortcuts", without defining them. Not verified: Not executed. Bucket: `other`. `other` is right: the user
  chooses the shortcut and can change it back.
- Decision: One question settled 8 findings: "Should Farhelm refuse to save something that can never work?" The
  maintainer chose "Fix them all" on 2026-12-24: The editor refuses with the reason, or the limit goes away. Templates
  that are already stuck can be deleted. For this finding that means `fix code`. In their feedback on the council's
  opinion, which doesn't change the scope, they added: "Yeah, these are just basic UX issues, and unless there is
  extreme complexity, we should just fix them."
- Completion criteria: Reserve Undo and Redo for both platforms and add them to the test's expected list. About 8 lines,
  tests included.
- Execution: planned in `plans/queue/voice-stops-and-sends.md`

## permission-wire-word-test-skips-two.md

- Outcome: `fix code`
- Assessment: Farhelm remembers a chosen permission mode by name. A test makes sure that the saved name matches the one
  that launches record, but it leaves out Guarded and Custom. If one of those names drifted, a remembered choice could
  be forgotten without a test noticing. Both are correct today. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. launch.rs `permission_wire_words_match_serde` iterates Yolo, Approve, SmartApprove and Chat,
  while its text says "every permission". `LaunchPermission::ALL` has six entries, and `wire_word` has arms for Guarded
  and Custom. R-BCYZQ (CONTRACT/launch-agent-options.md) names this test as enforcement. Bucket: `other`. `other` is
  right: only a test is incomplete.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Loop over the full list of permissions instead of a hand-written one. About 7 lines, tests
  included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## agent-create-recipe-refusal-names-no-flag.md

- Outcome: `fix code`
- Assessment: An agent asks for a session in a new sandbox but mistypes the sandbox recipe's name, or asks for a folder
  other than home. The refusal says only 'a flag names a recipe that is unavailable here' or 'a flag a new environment
  starts in its home directory', so the agent has to guess what to correct. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. flag_for falls back to 'a flag' and has no entry for 'host' or 'folder'
  (crates/farhelm-helm/src/agent_launch.rs:92-106), which are the fields apply_template uses for an unknown recipe or
  place and a non-home folder (crates/farhelm-proto/src/launcher.rs, step 5). Still current after b3c7bad9c: the check
  it added deliberately lets an unknown recipe through to 'the ordinary refusal from template application'
  (crates/farhelm-helm/src/agent_requests.rs:4550-4559). refusals_name_the_template_or_flag_at_fault tests only --model.
  Not verified: The exact messages were not observed running. Bucket: `other`. other is right: nothing is launched and
  only the message is unclear.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Map the folder to --cwd and the placement to --recipe, reword the folder reason so it reads after
  an option name, and extend the existing test. About 30 lines, tests included.
- Execution: planned in `plans/queue/agent-commands-answer-cleanly.md`

## yolo-provenance-switch-back-untested.md

- Outcome: `fix code`
- Assessment: Someone picks YOLO for Codex, switches to an agent that always runs that way, then switches back. Farhelm
  promises that Codex shows its guarded default again. That works today, but no test tries it, so a later change could
  silently bring YOLO back. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  launcher.rs:175-182 drops a permission equal to the source agent's default, which gives the promised result.
  `custom_templates_and_harness_switches_preserve_the_permission_contract`, R-05AM3's only cited test, starts from
  Claude with Custom, makes single switches and never holds YOLO. `a_default_yolo_does_not_follow_to_the_next_agent`
  (draft_tests.rs:479) covers only the second leg, from a fresh draft. The other calls of `reconcile_harness_selection`
  in launcher.rs tests go to OMP or Antigravity. Not verified: Tests elsewhere in the app were searched only by name.
  Bucket: `other`. `other` is right: the behavior is correct.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a test that goes from Codex with explicit YOLO to Goose, Pi or OpenCode and back, and expects
  Guarded. Cite it in the rule. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## grok-restart-permission-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: Someone restarts a Grok session with a different permission mode. A test claims to make sure that the new
  mode is used, but it would pass even if the restart kept the old one. The feature works through code shared with
  Claude, which has a real test. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  agent_kind/mod.rs:4737 builds both commands by hand and never runs the restart code that picks one. It checks that the
  id is filled into its own template, which `grok_resume_argv_fills_only_the_verified_uuid` (4686) already covers, and
  its last assertion compares two literals of its own. e2e/restart_with_resume.rs has no Grok case. No spec file cites
  the test. Not verified: The Claude end-to-end test was not re-read. Bucket: `other`. `other` is right: only a test is
  weak.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Delete the test, since other tests cover what it really checks. Or build both snapshots from two
  stored Grok launches that differ only in permission. About 45 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## omp-offer-test-passes-on-version-gate.md

- Outcome: `fix code`
- Assessment: Farhelm must not offer to continue an OMP conversation when its saved record is missing, broken or another
  agent's. The test for that passes because of a different check, so losing the real one would go unnoticed. Pi's half
  of the test is sound, and the product works today. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. agent_kind/mod.rs `locator_round_trips_hostile_paths_and_controls_the_offer` calls `restart_offer(…, 0)`
  for the fileless, foreign and malformed cases. `restart_offer` returns NotCaptured for OMP at version 0 before it
  reads the record; the test's own `unproven_offer` shows that a valid OMP record gives the same answer. The
  `filled_resume_argv` assertions beside them do read the record. R-G6Q9K and R-2RD14 cite this test. Not verified: Not
  run. Bucket: `other`. `other` is right: only a test is weak.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Use the proven version for OMP in those three checks. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## agent-command-hangs-on-dead-link.md

- Outcome: `fix spec+code`
- Assessment: Your laptop changes network while connected to a remote host, reconnects, and you later quit Farhelm. An
  agent on that host that asks Farhelm for something can hang, for up to about 40 minutes when it creates a session,
  instead of being told at once that Farhelm is not connected. Deleting that session can wait as long. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. agent_relay.rs: admitting a connection retires
  older ones only when the owner changes, and routing takes the last registered one with no liveness check, so it falls
  back to a dead older one once the newer goes. The budgets add up as the finding says: 30 s, plus 9 min for approval,
  plus 30 min for an environment launch (about agent_relay.rs:721-728), and the delete lock is kept up to 10 min more.
  connection.rs:359-382 has no read deadline. R-D7275 says ordinary SSH hosts 'have no input-silence deadline'. R-5910C
  requires such commands to 'fail at once'. Not verified: How long a remote host really keeps the dead SSH session; that
  depends on its network settings. Not run. Bucket: `other`. other is defensible because several events must line up and
  nothing is lost; high is arguable for the length of the hang.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix spec+code`. Rules to change: R-D7275, R-6E396.
- Completion criteria: Give ordinary SSH connections the same heartbeat and silence deadline that hosts with tunnels
  already have, within R-6E396's version limits. Simply retiring older links is not safe, as the finding explains. About
  90 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## upload-tests-miss-their-property.md

- Outcome: `fix code`
- Assessment: Farhelm stops oversized uploads before writing the extra bytes, limits how many run at once, and waits for
  uploads to end when a session is deleted. All three work today, but the tests named after them would still pass if
  they broke. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. In
  crates/farhelm/tests/e2e/attachment_uploads.rs: the test at 507 reads results through next_outcome, which skips
  acknowledgements (218), so writing before the size check would pass. The test at 1914 never fills the eight slots, and
  the limit tests (about 1152 and 1996) never commit. The test at 2141 doesn't observe the waiting. The code in
  crates/farhelm-supervisor/src/service/uploads.rs has all three properties. Not verified: No mutation was run. Bucket:
  `other`. `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert that no acknowledgement exceeds the declared size; fill the other slots before the commit
  and expect one more upload to be refused; add a unit test that the abort stays pending until every upload has ended.
  About 65 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## checkout-retry-tests-miss-duplicate-record.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. If a future change recorded the same working folder twice when a create is
  retried, the tests meant to catch it would still pass. Confirmed. Checked on main (`230cbcdb1`) by reading the code,
  not reproduced. core.rs:38290-38297 and about 41712-41719 only check that some record exists. store.rs:4137-4157
  returns the first matching row, so a second one is invisible. A helper that lists all rows exists at store.rs:4290.
  Bucket: `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert that exactly one record exists, using the existing helper. About 8 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## create-retry-tests-skip-stored-session.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. When Farhelm retries creating a session, it must refuse a retry whose prompt or
  options changed; a future mistake there could go unnoticed and start the agent with the wrong ones. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. core.rs:19044-19081 and 19087-19165 build the reservation
  by hand with no stored session, so validate_retry (core.rs:10665) takes its missing-row branch rather than the
  comparison. The nearby test at core.rs:19259 does store one, but with no prompt or extra options. These tests are the
  only named enforcement of R-6K6BY and R-NCDCD. Bucket: `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Store a session with a prompt and options in those tests, sharing the seeding code with the
  neighboring test. About 50 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## oversized-wrapper-restart-test-skips-prefix-check.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. Sessions with a very long wrapper command from before the limit must still
  restart; a future change that refused them would not be caught. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. core.rs:20638-20760 changes only the id and folder of a plain command entry (built at
  core.rs:21825). The wrapper handling in the launch (core.rs:16268-16277 and 3226-3231) is therefore skipped, and the
  oversized prefix is never examined. Bucket: `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Give the test's entry the wrapped launch it is meant to restart. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## unknown-ownership-version-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. Farhelm must not offer to resume a Codex conversation saved in a form it does not
  recognize; a future change that did so could go unnoticed by this test. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. core.rs:25543-25645 seeds a conversation that is never resumable, so the expected
  'nothing to resume' holds whatever the version number. R-YNEAA cites this test and a sibling as its enforcement. Not
  verified: The finding says the offer decision itself is also tested in agent_kind/codex.rs:756-789; I did not read
  that test. Bucket: `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Seed a verified conversation, and first assert that the known version does offer Resume. About 20
  lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## omp-missing-reporter-test-cannot-fail.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. If Farhelm stopped noticing that its add-on for the OMP agent is missing, the test
  for it would still pass, because another refusal looks the same to it. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. core.rs:26859-26958 checks only the kind of the error. vendor/omp.rs:162-193 gives
  that kind for the missing file, but the later refusal at vendor/omp.rs:209-225 has the same kind, so removing the
  first check would not fail the test. Bucket: `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Also assert the message that is specific to the missing file. About 4 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## mac-forwarder-test-checks-legacy-hooks-only.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. On a Mac, agents must report through a stable copy of Farhelm's program; a future
  change that broke this in real launches could pass the test. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. core.rs:29413-29480 calls a helper that exists only for tests (core.rs:16136). Real launches go
  through core.rs:16159-16178, which passes the program path on its own line, so a mistake there would not be seen.
  R-ND8DR cites this test. Not verified: Whether a Mac end-to-end test elsewhere would catch the mistake. Bucket:
  `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Call the function real launches use from the test. A full create in the test is the larger
  alternative. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## create-fingerprint-test-pins-one-form.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. If a future version changed how it recognizes a retried create that has a first
  prompt, a retry across an update would be refused as a different request, and no test would warn. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. core.rs:1949-1955 defines a separate form for creates with
  a prompt. The test at core.rs:29949-30037 pins fixed values only for the plain and the named forms. A search of the
  crates found the prompt form's label only at core.rs:1952 and core.rs:9883. R-W1XCE says these forms are frozen.
  Bucket: `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a fixed expected value for the prompt form to the existing test. About 14 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## restart-races-conversation-switch.md

- Outcome: `fix spec`
- Assessment: You clear the conversation inside an agent just as you restart its session. Farhelm may stop the agent and
  then refuse the Restart. Usually a second Restart works, but right after a clear in Codex, Restart may no longer be
  offered. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. core.rs:13347 collects waiting
  reports, then takes its snapshot near core.rs:13530 and stops the agent. If another pass records the new conversation
  meanwhile, store.rs:5230-5234 refuses the relaunch, and core.rs:14119-14127 reports that nothing was relaunched.
  R-BPTZ2 accepts resuming the earlier conversation, but describes a refusal after the stop only for directly integrated
  agents, also after its latest edit in 922007e57 (#5451). R-75ND8 accepts gaps with 'an earlier conversation or none'.
  The agent's own conversation record is not touched. Not verified: The case with no Restart offered afterward rests on
  the finding's reading of the Codex and Grok code, which I did not re-read. Not run. Bucket: `other`. other is right: a
  window of seconds, and the conversation stays in the agent's own history.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-BPTZ2.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in
  R-BPTZ2 that this refusal after the stop is accepted for terminal agents too, because comparing once more just before
  the stop would only narrow the window. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## grok-clock-step-back-keeps-old-conversation.md

- Outcome: `fix spec`
- Assessment: While you use Grok, the computer's clock is set back and you then start a new conversation. Farhelm
  ignores the change because it looks older, so a later restart brings back the earlier conversation instead of the new
  one. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. merge_report in
  crates/farhelm-supervisor/src/agent_kind/grok.rs (~210-262) accepts a different conversation only with a strictly
  newer time, and later reports for the refused conversation cannot fix it. The time comes from Grok's report
  (crates/farhelm/src/hook.rs ~818-855). The code path is confirmed; the harm depends on how Grok makes that time. Not
  verified: Whether Grok uses the wall clock for this time. The refused conversation should still exist in Grok's own
  history; I did not check that. Bucket: `other`. `other` fits while the premise is unverified. The same finding was in
  `highest` in October, because resuming the wrong conversation counts as lost work.
- Decision: One question settled 18 findings: "Is this behavior fine, so that Farhelm's written rules should just say
  so?" The maintainer chose "Change two in the app, accept the rest" on 2026-12-24: The unread mark survives a restart
  (about 80 lines), and files saved on a Mac get the normal warning for downloads (about 40 lines). The other 16 are
  written into the rules, with the reason. For this finding that means `fix spec`. Rules to change: R-AZTQ6.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Restore the
  earlier acceptance and its reason to the ordering rule: ordering reports by arrival after the clock moved back would
  risk accepting late ones. No code change.
- Execution: planned in `plans/queue/rules-sessions-and-launching.md`

## closed-run-carry-test-never-closes.md

- Outcome: `fix code`
- Assessment: When you restart an agent, Farhelm names every message that was still waiting. The test for that never
  actually closes the old run, so a change that forgot the waiting messages on closing would pass, and your unsent
  messages would vanish without a word. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  Point 1: runtime/tests.rs:3643-3663 installs a core in a handle that reports Closed and never calls close(), although
  its doc says that closing must not have emptied the queue. mark_closed (runtime.rs:3843-3846) leaves the queue alone
  today. Point 2: no test feeds an agent event after a close and reads the carry. Point 3: the fallback at
  service/core/direct_agents.rs:3556-3565 is not reached with a moved conversation; clear_gated_agent
  (service/core/tests/direct_agents.rs:4912) answers a clear with the same session/load reply. The two product defects
  behind points 2 and 3 are queued separately (prompt-released-as-restart-closes-shown-sent.md,
  trailing-restart-fallback-stale-queued-warnings.md). The held plan keep-typed-messages.md, PR 6, lists the test 'A
  queued prompt released after the close is warned about', which is point 2. Not verified: Point 3 rests on the helpers'
  text and a search, not on reading every test that uses them. Bucket: `other`. other is right for a test gap; the
  defects behind it have their own entries.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Point 1 only: serve the core in a handle, call its real close, then read the carry. Leave points
  2 and 3 to the plan and finding that fix those defects. About 12 lines, tests included.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## reload-first-stage-test-stand-in-unsignalable.md

- Outcome: `fix code`
- Assessment: A test is meant to prove that reloading an agent handles a start that is still in progress. Its stand-in
  process does not look like a real one, so Farhelm could stop handling that case correctly and the test might not
  notice. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The test at
  service/core/tests/direct_agents.rs:7046 starts `sleep 600`. Farhelm only recognizes a starter whose arguments end in
  its socket path (`names_socket`, hosts/process.rs:166). The sibling test at 9334 uses a shell loop with that argument
  and its comment explains why. Not verified: Not run; no broken version of the product code was tried against the test.
  Bucket: `other`. `other` fits: the product is not known to be wrong.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Use the sibling test's stand-in process and assert it was actually ended. About 15 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## permission-after-turn-hides-reported-action.md

- Outcome: `fix spec+code`
- Assessment: The agent describes a command while answering, finishes its answer, and only then asks permission to run
  it. Farhelm may show just the wording of the question and not the command it was told about, so you could allow
  something you were not shown. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. When an
  answer ends, end_turn calls cancel_running_calls (direct_agent/acp.rs:4831), which drops what is kept about each
  running call, and the answer clears the lost-details guard (acp.rs:3715). A later request naming that call finds no
  running call, starts from an empty action and shows only what the request itself gives (acp.rs:4087-4103), with Allow.
  A turn replaced by the next message keeps its calls, so only a finished answer is affected. The test
  a_request_after_its_call_ended_names_a_call_of_its_own (acp/tests.rs) covers calls the agent itself ended, not calls
  Farhelm ended. Not verified: Whether the agent does this. Its release notes (1.5.10) describe permission requests
  after a turn; no recorded session shows one naming an earlier call without repeating the command. Bucket: `other`.
  Looks like `highest` if the agent is shown to ask this way: an approval would hide its command. `other` fits what is
  established.
- Decision: One question settled 13 findings: "Should a question or approval always show everything you are agreeing
  to?" The maintainer chose "Fix all" on 2026-12-24: Every question and card shows the whole action and what it leads
  to, or says what it can't show. Where Farhelm no longer knows what was reported, it withdraws the request and says so.
  For this finding that means `fix spec+code`. Rules to change: R-2G0T3.
- Completion criteria: Remember which calls Farhelm itself ended with a turn, and cancel a later request about one of
  them with a warning, or show the kept command in it. Surviving a Farhelm update needs a new saved-state format;
  keeping it in memory only is the smaller shape. About 120 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## bytes-cut-marker-reports-whole-size.md

- Outcome: `fix code`
- Assessment: You look at a large file change or a long command output in the Farhelm interface. It ends with a note
  such as '[40000 bytes cut]', but that is the size of the whole text and not of the missing part, so you cannot tell
  how much you are not seeing. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  transcript.rs:88-98 (clamp_text) puts text.len() in the marker and never subtracts what it keeps. The module docs
  (transcript.rs:10-11) promise 'a marker saying how much was cut'. It applies to tool output and diffs from about 32
  KiB in all, 16 KiB for each side of a single diff (fit_body, 206-238), and to prompts, notices, titles and stderr
  lines. Text cut twice names the already shortened size. The only tests check just the ending 'bytes cut]'
  (acp/tests.rs:809, 827). Not verified: How often Antigravity itself sends output that long rather than shortening it
  first. Bucket: `other`. other is right: a wrong number and nothing lost.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Work out the kept length first and report the difference, reserving room for the widest number,
  and assert the number in a test. Alternatively reword the marker to give the whole size ('cut from N bytes'), which
  also stays closer to right when text is cut twice. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-direct-agent.md`

## direct-reconnect-backoff-never-resets.md

- Outcome: `fix code`
- Assessment: A session in the Farhelm interface has been running for days and lost its connection to the agent a few
  times, or once for a quarter of a minute. From then on even a tiny interruption can leave the session showing as
  unknown for up to ten seconds, and messages you send in that time are refused. Nothing is lost and it recovers by
  itself. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. runtime.rs:3657 sets the delay
  once, 3755 waits it and 3758 doubles it after every lost or refused connection up to 10 s (269-271). Nothing resets it
  after a successful adoption. shared.wake cuts the wait short only on a close. Terminal sessions limit reconnects
  within a time window instead, so they recover (hosts/terminal.rs, reconnect: reconnects.retain by RECONNECT_WINDOW).
  The finding's figures are right: 200 ms doubling reaches the cap after six losses. Not verified: How often a healthy
  local connection drops, for example on a loaded machine or after sleep. Bucket: `other`. other is right: at most ten
  seconds of delay and nothing lost.
- Decision: One question settled 29 findings: "Should one slow, failed or oversized thing be kept from breaking or
  blocking everything around it?" The maintainer chose "Fix all" on 2026-12-24: Farhelm retries a failed check before
  giving up, does slow work without holding up other actions, and refuses an oversized request instead of dropping the
  connection. Whatever it does to be faster falls back to the slower way when it fails. For this finding that means
  `fix code`.
- Completion criteria: Reset the delay to its first value once a connection was adopted, or only after it stayed up for
  some seconds, so that a host failing right after adoption still backs off. About 45 lines, tests included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## long-stderr-line-dropped-from-error.md

- Outcome: `fix code`
- Assessment: You start an agent in the Farhelm interface and it fails, printing its reason as one very long line.
  Farhelm drops that line, so the session's error shows an older, unrelated line or no reason at all, and nothing says
  that output is missing. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  runtime.rs:1013-1020 feeds stderr with a 4 KiB bound and ignores what was dropped; Lines::feed drops the whole line
  (runtime.rs:470-472, 484-488) and finish returns nothing while skipping (525-529). So on_stderr_line never sees it: no
  startup notice, no count, nothing in the kept last lines. The cut at 1127 therefore never cuts anything. excerpt()'s
  doc (1480-1482) says the newest line is always there, cut to fit. The existing test
  an_overlong_last_stderr_line_is_cut_into_the_excerpt (runtime/tests.rs:1043) uses a line of about 1000 bytes, below
  the bound. R-8SQ2T asks for the last few nonblank lines, at most 500 bytes, and names no exception. Not verified:
  Whether a shipped agent ever prints one line over 4 KiB. Bucket: `other`. other is right: a lost diagnostic in one
  unusual case.
- Decision: One question settled 55 findings: "Should an action that fails, is refused or is dropped always say so where
  you are looking?" The maintainer chose "Fix them all" on 2026-12-24: Whatever was dropped or refused is reported where
  you acted, or in the notifications if you have moved on. A download goes on when you switch sessions, and the
  notifications say when it is done. For this finding that means `fix code`. In their feedback on the council's opinion,
  which doesn't change the scope, they added: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- Completion criteria: Use the beginning of a dropped stderr line, which the line splitter already returns (512 bytes,
  as much as is kept anyway), as the line, with a mark that it was cut. About 35 lines, tests included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## shell-tab-upload-during-restart-says-no-session.md

- Outcome: `fix code`
- Assessment: You restart an agent and, while it restarts, drop a file into one of the session's shell tabs. Farhelm
  says there is no such session, though it is right there. Trying again a moment later works. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. `handle_begin_upload` (handlers.rs:2744) looks the session up and
  answers not found (around 2786-2797). Restart takes the session out of that map while it works (core.rs:14158-14212)
  and keeps it in a separate list of restarting sessions that this handler does not check. A later upload step does wait
  for the restart (uploads.rs:876). Not verified: Not run; how long the window lasts was not measured. Bucket: `other`.
  `other` fits: a wrong message; the file is untouched and a retry works.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: When the session is in the restarting list, wait for the restart or answer that the session is
  restarting. Add a test. About 30 lines, tests included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## checkout-dispatch-test-wrong-refusal.md

- Outcome: `fix code`
- Assessment: A test should show that creating a session with its own checkout reaches the right code. It fails earlier
  for a different reason and still passes, so that kind of session could stop working without the test noticing.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The test at handlers.rs:8140 only
  asserts that the error does not contain "not supported yet". Its folder name "bar" differs from the computed "bar-1",
  so the request stops as a conflict (core.rs around 10571). Corrected: the missing root folder is not the cause, since
  it is created at core.rs:10512. Nothing checks that a checkout was recorded. Not verified: Not run; the exact error
  was derived from source. Bucket: `other`. `other` fits: the product is not known to be wrong.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Use the matching folder name and assert the specific result that only the checkout route gives.
  About 15 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-sessions.md`

## missing-socket-rules-contradict.md

- Outcome: `fix spec`
- Assessment: One of Farhelm's rules says that a terminal is never taken for ended while its process runs. Another says
  that it counts as ended when its connection file is missing. Someone changing this code could follow the wrong one and
  make a running agent show as ended, or add checks nobody wants. Confirmed. Checked on main (`230cbcdb1`) by reading
  the code, not reproduced. R-HQRVS (hosts/CONTRACT.md): 'A socket is never judged gone ... while the process table
  shows a live process'. R-HR1TV (service/core/host_handover/INTERNALS.md): absent when 'its named socket is unserved or
  missing'. The code follows each in its own place: confirm_with_process in hosts/client.rs searches for the process,
  and by_named_socket in host_handover.rs reads NotFound as absent with no search. R-EQ4P1 makes outside removal
  unsupported and asks for no code. R-ESHTV also says plainly that a missing socket file is gone. Bucket: `other`. other
  is right for spec text.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-HR1TV, R-HQRVS.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Say in
  R-HR1TV that the startup check of a row's named socket makes no process search, because a missing file means outside
  removal (R-EQ4P1), and limit R-HQRVS to what connecting to a socket decides. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## input-encoded-before-replay-ends.md

- Outcome: `fix spec+code`
- Assessment: Farhelm has just restarted and is still catching up on a terminal's recent output. If you paste or press a
  key at that moment, it may be sent the way an earlier program expected, so a multi-line paste could run line by line.
  Partly correct. Checked on main (`230cbcdb1`) by reading the code, not reproduced. `send_input` (grid_stream.rs
  around 1065) encodes from the current modes without checking `caught_up`; attach catch-up (426) waits only for the
  size, and attach refuses only unavailable hosts (handlers.rs:1732). Agent prompts do check it (core.rs:13236).
  Narrowed: adoption restores the last snapshot first (hosts/terminal.rs:1758-1773), so modes are wrong only if they
  changed after that snapshot. Not verified: Whether a viewer can really be attached and typing before the replay ends;
  that needs a timed run. Bucket: `other`. `other` fits while the timing is unproven. It would be `highest` if a viewer
  were shown to go live before the replay ends.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec+code`. Rules to change: R-M37BD.
- Completion criteria: Have a new viewer wait, up to a limit, until the terminal has caught up before it is shown as
  live; state that in the attach rule. About 60 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## resize-drag-test-skips-settle-rule.md

- Outcome: `fix code`
- Assessment: While you drag a window edge, Farhelm should wait until you pause before redrawing the terminal. The test
  for that may send its size changes so fast they merge into one, so a flickering redraw could return unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The test at grid_stream/tests.rs:633-667
  waits only for each size to be recorded, not for a frame at that size. With an 8 ms minimum cycle (grid_stream.rs
  around 228) several sizes can fall into one cycle. The sibling
  `a_resize_drag_during_a_long_catch_up_resets_once_it_settles` waits for a frame per width. R-7MX1P cites only the weak
  test. Not verified: Whether the sizes really merge; that needs running the test with the pause rule removed. Bucket:
  `other`. `other` fits: the product is not known to be wrong.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Wait for a frame at each width, as the sibling test does. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## half-paste-tests-cancel-before-pump.md

- Outcome: `fix code`
- Assessment: If your connection drops halfway through a paste, the program must not receive half of it. Three tests for
  this end the connection before the paste is even looked at, so they would pass if that protection broke in those
  situations. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The tests at
  crates/farhelm-supervisor/src/service/grid_stream/tests.rs:1090, 1254 and 1346 queue a part and then cancel at once.
  Pump::run (grid_stream.rs ~1213-1246) checks cancellation first, so the part is never read. The tests run on a single
  thread by default (farhelm-testtrace-macros/src/lib.rs ~247). Correction: a_paste_past_the_backlog_writes_nothing
  (1303) does wait, so the property has partial cover. grid/CONTRACT.md:255-262 (R-FV73M) cites two of the weak tests
  and R-JK0YV cites the takeover one. Not verified: Not run with the protection removed. Bucket: `other`. `other` is
  right: a test gap; reading the code shows correct behavior.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Wait until the queued part has been taken before cancelling, using the wait the neighboring test
  already has. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-restart-and-launch.md`

## process-reader-tests-cannot-fail.md

- Outcome: `fix code`
- Assessment: Nothing is wrong today. A future mistake in how Farhelm refuses an over-long command line on Linux, which
  it reads to tell which agent a report came from, could go unnoticed. Partly correct. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. All three points hold for the tests named. procs.rs:2360-2367 asserts only that the
  first entry is not empty. The last assertion near procs.rs:2158 is always true, because the test has already found its
  own row. The Linux size and termination refusals (procs.rs:1113-1131) have no test in this module; only the macOS
  parser does. Corrected: other tests do compare the live reader's exact contents. core.rs:20157-20162 checks a child's
  last two arguments, and the macOS-only test at procs.rs:2235 checks all of a child's arguments. A reader returning the
  wrong region would therefore fail elsewhere, so only the Linux refusals are really unguarded. Not verified: The
  callers in hosts/stop.rs and hosts/process.rs were seen only as call sites. Bucket: `other`. other is right.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Compare the live read with the test's own arguments, drop the always-true assertion, and test the
  Linux byte handling at and just over the limit. The last part may need the byte handling split into its own function.
  About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## grok-build-parent-correction-untested.md

- Outcome: `fix spec`
- Assessment: If a Grok started inside a Grok session reports first, Farhelm should switch back to the outer
  conversation so that Restart resumes the right one. The only full test of this uses an old Grok version that can no
  longer be started. For the current one, nobody has shown whether it works. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. R-5JY58 cites grok_parent_corrects_a_child_first_selection (hook_identity.rs:3616),
  whose doc says 'A nested old Grok', and a procs.rs unit test that calls grok_corridor with unified=false
  (procs.rs:3115-3187). R-WCS3E makes Grok Build 2.x the only Grok for new launches. Its end-to-end tests
  (hook_identity.rs:4059, 4152, 4193, 4229) start no nested Grok. For 2.x the reporter is a Node backend below the grok
  process (procs/grok.rs:6-7), and a correction needs the outer backend among the nested one's recorded ancestors. A
  search of the Grok rules and .agents/real-agent-tui.md found nothing that says so. Not verified: Whether a real Grok
  Build runs its shell tool below the outer backend, and so whether the switch back can work at all. Only a real process
  tree would show it. That no other test exists rests on a text search. Bucket: `other`. other is right today. If a real
  process tree showed that the switch can't work, resuming the wrong conversation could move it to high.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix spec`. Rules to change: R-5JY58.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Either say
  in the rule that the tests cover only the old Grok and that the current one is unproven, or add a nested private
  backend to the current Grok's fixture and test the switch. The test would rest on an unverified process tree until
  someone records a real one. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## oversized-report-test-ignores-size-limit.md

- Outcome: `fix code`
- Assessment: Agents leave small notes on disk that tell Farhelm which conversation to resume. Farhelm refuses oversized
  ones to protect itself. If that limit were removed by accident, the test meant to catch it would still pass.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hook_report.rs,
  reading_rebounds_the_file_and_its_evidence, writes MAX_REPORT_FILE_BYTES + 1 spaces and asserts only is_err(). Spaces
  are not JSON, so read_report fails at the parse even without the size check.
  an_oversized_ancestry_is_cut_to_fit_the_file covers only the writer. The check itself is present and right. Bucket:
  `other`. other is right for a test gap.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Write a valid report followed by spaces: at the limit it must read, one byte past it must be
  refused for its size. About 12 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## report-format-pin-omits-optional-fields.md

- Outcome: `fix code`
- Assessment: While Farhelm updates, an older and a newer version exchange small notes about which conversation an agent
  is in. If a later change renamed one of three fields the test leaves out, notes written during an update could lose
  details, and Restart might not learn the newest conversation. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. hook_report.rs: transcript_path, agent_id and ancestry_ended are left out of the file when
  empty, and default to empty on reading (struct at about line 143-161). The fixture report() leaves all three empty, so
  the pinned JSON in the_report_file_shape_is_pinned never contains them, while its doc says that the shape 'under one
  version never drifts' and R-HP63B and R-1Q22S cite it. The other uses of these names in hook.rs are vendor payloads or
  Rust fields, not the file's JSON. Not verified: That no end-to-end test writes such a file by hand was checked by
  search only. Bucket: `other`. other is right for a test gap.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Give the pinned fixture a value for each of the three fields, and read the same JSON back. About
  12 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## older-supervisor-says-database-needs-upgrade.md

- Outcome: `fix code`
- Assessment: An older version of Farhelm finds data that a newer version has already converted. It refuses to touch it,
  which is right, but it says that the data needs upgrading to the older version. That points you in the wrong
  direction: what you need is the newer Farhelm. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. crates/farhelm-supervisor/src/store.rs:1835 tests `version != SCHEMA_VERSION && !may_migrate` and says the
  database needs upgrading, also when it is newer. The right message exists at 2858-2861 but isn't reached on this path.
  The tests at 9070 and 13422 don't cover the combination. R-BPV4V, R-K25S1 and R-0GZCQ apply. Not verified: How a
  normal user would get here wasn't established; it takes an older version starting after a newer one. Bucket: `other`.
  `other` is right: a wrong message on a refusal that is itself correct.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Say that upgrading is needed only when the data is older, so that the existing message for newer
  data is used otherwise. About 15 lines, tests included.
- Execution: planned in `plans/queue/hosts-reconnect-with-reasons.md`

## session-outcome-policy-test-not-exhaustive.md

- Outcome: `fix code`
- Assessment: Farhelm has rules for how a session's recorded ending may change, for example from running to exited. They
  are right today. The test that says it checks every combination leaves out a third, so a later mistake there could go
  unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  transition_policy_covers_every_state_and_transition (crates/farhelm-supervisor/src/store.rs:8348) is a hand-written
  list with nothing that makes the compiler ask for a new case, contrary to its documentation. The 12 missing pairs are
  as the finding lists them. One of them, a stop request on a failed session, is covered nearby (8714). The arms of
  apply (500-600) read as correct. Not verified: Whether service tests exercise some of the missing pairs indirectly was
  not checked. Bucket: `other`. `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add the 12 missing rows and drop the claim that the compiler enforces completeness. Generating
  all pairs from lists would be larger. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## seal-test-misses-empty-metadata.md

- Outcome: `fix code`
- Assessment: Farhelm can close an environment so that no more sessions start in it, also when it has never held one.
  That works, but only the case with earlier sessions is tested, so breaking the other would go unnoticed. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. The test at
  crates/farhelm-supervisor/src/store.rs:9104 inserts sessions first, and that creates the metadata row
  (next_creation_seq, 3370). The insert half of the upsert at about 6725 therefore never runs. I found no shipped route
  that closes an environment without that row. Bucket: `other`. `other` is right: test only, the product is correct
  today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Seal a new store without sessions in a test and check that it reads back as sealed. About 12
  lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## stale-generation-admission-untested.md

- Outcome: `fix code`
- Assessment: After you restart an agent, a late message from its previous run must not change which conversation
  Farhelm resumes. Farhelm handles that today, but no test would notice if the check were lost, and a session could then
  resume the wrong conversation. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Both
  updates in crates/farhelm-supervisor/src/store.rs (functions at 6215 and 6282) require the current generation. The
  test at 9785 uses generation 0 throughout. The one at 11171 is refused because the pin was cleared, not because of the
  generation. replace_reported_conversation_if_current (6173) has the same gap. R-BT97N and R-ARM0G need the check. Not
  verified: No mutation was run. Bucket: `other`. `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Raise the generation in a test, keep everything else matching, and assert that each of the three
  writes with the old generation changes nothing. About 30 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## upgraded-schema-constraints-unchecked.md

- Outcome: `fix code`
- Assessment: Data upgraded from an older Farhelm should be guarded by the same limits as data in a new installation. It
  is today, but the comparison test skips two of the limits, so an upgrade that lost one would go unnoticed. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. migrated_and_fresh_schemas_agree
  (crates/farhelm-supervisor/src/store.rs:9411) doesn't probe the checks on the owner fields (1897-1899 new, 2718-2720
  upgraded) or on failed_before_host (1883-1884 and 2827-2828). The definitions agree by reading. Bucket: `other`.
  `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add probes with invalid values for those fields next to the existing ones. About 25 lines, tests
  included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## seal-test-omits-launching-sessions.md

- Outcome: `fix code`
- Assessment: Deleting the last session of a container or sandbox also deletes the environment. A session that is still
  starting must count, so that its environment isn't removed under it. It does count today, but no test would notice if
  it stopped counting. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The query at about
  crates/farhelm-supervisor/src/store.rs:6710 counts every other row whatever its state. The test at 9104 has only an
  exited one, and the handlers' tests plant a running one (service/handlers.rs:11828). None has a launching one. R-NE49M
  and R-5HNEH apply. Not verified: No mutation was run. Bucket: `other`. `other` is right: test only, the product is
  correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Repeat the refusal in the existing test with the other session still launching. About 12 lines,
  tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## sealed-refusal-cannot-be-read-back.md

- Outcome: `fix code`
- Assessment: Nothing goes wrong for you today. Farhelm can save the reason it refused a new session, and one of those
  reasons could be saved but not read back. Nothing saves that one now; if a later change did, repeating the request
  would give a confusing error. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/farhelm-supervisor/src/store.rs:1109-1132 writes "sealed", and the reader at 1137-1150 doesn't know it. The
  test at 14588 lists eight kinds and leaves out two, this one included. No shipped path saves it: the refusals through
  refuse_when_sealed in service/core.rs (9590, 9698, 9723, 13412) are returned without being recorded, and the comment
  says so. Bucket: `other`. `other` is right: no effect today.
- Decision: One question settled 12 findings: "Should these internal loose ends be tidied, although nothing goes wrong
  today?" The maintainer chose "Fix the six small ones, drop the rest" on 2026-12-24: Each needs up to about 25 lines.
  For this finding that means `fix code`.
- Completion criteria: Read "sealed" back too, and add both missing kinds to the test. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## failed-delete-test-runs-test-only-code.md

- Outcome: `fix code`
- Assessment: If deleting a session fails, everything about it must stay as it was. It does today, but the test for part
  of this runs a separate routine that exists only for tests, so a mistake in the real one could go unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The test at
  crates/farhelm-supervisor/src/store.rs:15037 calls delete_session_settling_reservations (5812), which only tests use.
  The product calls delete_session_archiving_memberships (4439, from service/teardown.rs:945).
  failed_row_delete_restores_attachments_before_startup_reconciliation in teardown.rs uses the real path, but checks the
  row and the attachments, not the reservations. R-GYT7W applies. Not verified: No mutation was run. Bucket: `other`.
  `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Call the product's delete in that test. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## schema-migration-test-skips-command.md

- Outcome: `fix code`
- Assessment: When Farhelm upgrades old data, each session must keep the command that it was started with. It does
  today, but the test for that upgrade step doesn't look at the command, so losing it would go unnoticed. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. The schema 25 test at
  crates/farhelm-supervisor/src/store.rs:17030 asserts only the captured conversation and that the old columns are gone.
  The migrated command is never read back. Not verified: No mutation was run. Bucket: `other`. `other` is right: test
  only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Assert the command of the upgraded session in the same test. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## stale-launch-notice-untested.md

- Outcome: `fix code`
- Assessment: After you restart a session, a warning still in flight from the earlier launch must not appear on the new
  one. That works today, but if a later change broke it, no test would notice and the restarted session could show a
  stale warning. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  record_notification_within (crates/farhelm-supervisor/src/store.rs:7213-7250) requires the row's generation to equal
  the caller's in both statements, so the product is correct.
  session_notifications_cap_once_per_launch_and_follow_the_session claims to cover a launch the session has moved past,
  but its only wrong-launch call uses generation + 1 (store.rs ~13824), a future launch.
  notification_resolution_guards_recurrence (~13991) advances the launch but records only the new one afterwards. A
  change from '=' to '<=' would pass. Bucket: `other`. `other` is right: a test gap with correct product behavior.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Restart the fixture session once, then record with the old generation and assert it is refused.
  About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-store.md`

## refused-archive-trust-test-reads-early.md

- Outcome: `fix code`
- Assessment: When a delete is refused, Claude must keep trusting the session's folder. It does today, but the test
  looks before the background cleanup could have removed that trust, so a later mistake could go unnoticed. Confirmed.
  Checked on main (`230cbcdb1`) by reading the code, not reproduced. claude_trust_survives_a_refused_archive
  (crates/farhelm-supervisor/src/service/teardown.rs:2770) reads the config right after the teardown returns, but trust
  is removed by a deferred worker (teardown.rs, about 1085-1115). The sibling test at 2711 first waits on the
  working-copy lock that the worker holds. The rule is R-TG45F. Not verified: No mutation was run. Bucket: `other`.
  `other` is right: test only, the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Wait for the deferred worker the way the sibling test does before reading the config. About 8
  lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## recycled-pid-test-uses-absent-pid.md

- Outcome: `fix code`
- Assessment: When Farhelm cleans up a session, it must not kill an unrelated program that has since been given the same
  process number. It gets this right today, but the test meant to protect it uses a number that no program has, so a
  later mistake could go unnoticed. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The
  test at crates/farhelm-supervisor/src/service/sweep.rs:3707 uses the number of a child it already killed and asserts
  only that the sweep returns Ok. With no process there, nothing could be killed whether or not the identity check at
  sweep.rs:1513 runs. changed_root_identity_is_refused (sweep.rs:3765) tests the check in isolation, not that the sweep
  uses it. R-E9QT5 cites the weak test. Not verified: No mutation was run. Bucket: `other`. `other` is right: test only,
  the product is correct today.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Use a live child without Farhelm's marker, pass its number with a wrong start time, and assert
  that it survives the sweep. About 20 lines, tests included.
- Execution: planned in `plans/queue/tests-supervisor-stops.md`

## wide-character-over-erased-half-vanishes.md

- Outcome: `fix spec`
- Assessment: You are watching a program that shows Chinese, Japanese or Korean text or emoji in a terminal. If the
  program erases only the left half of such a character and then writes there again, the new character shows as a blank.
  It is also missing when you scroll back or copy, until the program redraws it. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. vendor/alacritty_terminal/src/term/mod.rs:2002-2018 (erase_chars)
  and 2118-2137 (clear_line Left) blank cells without touching the other half. input (1600-1612) writes the lead, then
  the spacer; write_at_cursor (1303-1311) sees the leftover spacer flag, is not on a lead, and calls clear_wide on the
  cell just written, which sets it to a space (term/cell.rs:378-386). The emoji-selector path writes the spacer the same
  way. Wider than the finding says: a narrow character followed by any other character hits it too, since the second
  write lands on the same leftover flag and blanks the first. Not verified: Not executed. No program or supported agent
  is known to erase exactly half a wide character. Bucket: `other`. `other` is right: a display and copied-text error
  with no known real trigger.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add this
  case to the closed list of accepted terminal differences: writing over a half-erased wide character can blank it until
  the program redraws. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## screen-text-tab-over-styled-blanks.md

- Outcome: `fix code`
- Assessment: When Farhelm turns the screen into plain text, a tab written across blank cells with some leftover styling
  can come out differently from other tabs. The words themselves are unaffected, and nobody is known to have noticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. is_blank in
  crates/farhelm-terminal-emulator/src/screen.rs (~122) requires no zero-width list at all, while snapshot/v1/paint.rs
  treats an empty list as blank. The vendored cell can hold an empty list when other extra data was set. The module's
  documented list of inexact tab cases does not include this one. Not verified: Not run. I found no visible consequence
  beyond spacing in extracted text. Bucket: `other`. `other` is right: no practical user effect.
- Decision: One question settled 12 findings: "Should these internal loose ends be tidied, although nothing goes wrong
  today?" The maintainer chose "Fix the six small ones, drop the rest" on 2026-12-24: Each needs up to about 25 lines.
  For this finding that means `fix code`.
- Completion criteria: Treat an empty zero-width list as blank, as the snapshot code does, and add one test row. About
  10 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`

## clipboard-write-naming-two-selections-lost.md

- Outcome: `fix spec`
- Assessment: You copy something inside a terminal program that asks the terminal to put it on both the clipboard and
  the middle-click selection. If it names the middle-click selection first, Farhelm ignores the copy. Pasting then gives
  you whatever you had copied before, with no message. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. vendor/vte/src/ansi.rs:1548-1556 passes on only the first letter of the target.
  vendor/alacritty_terminal/src/term/mod.rs:2188-2205 maps p and s to the selection and drops anything else but c.
  crates/farhelm-supervisor/src/service/grid_stream.rs:792-797 sends only an empty marker for a selection write, and
  crates/gui/farhelm-gui/src/terminal/attached.rs:1167-1171 counts it as a copy, so the "program handles selection
  itself" notice is withheld too. An empty target counts as the clipboard, and a list starting with c works.
  crates/farhelm-terminal-emulator/tests/side_effects.rs:93-105 covers single letters only. Not verified: Not executed.
  No program that sends such a list is known. That lists are valid input rests on the reviewer's reading of xterm's
  document. Bucket: `other`. `other` is right: a lost copy is recreated in a moment, and no program is known to trigger
  it.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add this
  case to the closed list of accepted terminal differences: a clipboard request that names several targets counts by its
  first one only. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## snapshot-reader-accepts-impossible-cells.md

- Outcome: `fix spec`
- Assessment: The rules say a saved terminal screen can only hold contents a real program could have produced. The
  loader accepts some impossible combinations, so a reader would trust a check that does not exist. Farhelm itself never
  writes such a screen. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. Reader::cell
  (crates/farhelm-terminal-emulator/src/snapshot/v1/wire.rs ~609-667) checks characters, counts, known flag bits, colors
  and links, but not whether the flag combination can occur. R-2YXHK says fixups "must hold only cells live output can
  make". The fuzz test's own documentation says the reader must cope with flags no output combines, which contradicts
  the rule. Not verified: Whether any impossible combination leads to more than odd drawing; I found none. Bucket:
  `other`. `other` is right: no route in shipped code.
- Decision: One question settled 61 findings: "Should the places where Farhelm's written rules are wrong or contradict
  each other be corrected?" The maintainer chose "Correct them all" on 2026-12-24: Changes to the rules only, except one
  that also touches code. If a rule and the app disagree and the app looks wrong, it comes back to you as a question.
  For this finding that means `fix spec`. Rules to change: R-2YXHK.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Narrow the
  rule to what the version 1 reader checks. Alternative: reject impossible combinations in the reader, which is more
  work and could refuse existing saved screens. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## snapshot-fuzz-omits-emoji-and-jamo-input.md

- Outcome: `fix code`
- Assessment: Farhelm saves and restores terminal screens and tests this with random input. That input never includes
  emoji style markers or Korean letters built from parts, so a mistake in restoring such text could go unnoticed.
  Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. The input lists in
  crates/farhelm-terminal-emulator/tests/snapshot_fuzz.rs:26-73 and in short_scripts (tests/snapshot.rs ~1630) contain
  neither U+FE0E/U+FE0F nor conjoining jamo, although the vendored width handling treats both specially. No failure is
  known. Not verified: Whether adding them exposes a failure; that needs a run. Bucket: `other`. `other` is right: no
  known failure.
- Decision: One question settled 189 findings: "How much should be spent on tests that can't catch what they claim to?"
  The maintainer chose "Fix the ones with an obvious repair that guard real behavior, drop the rest" on 2026-12-24:
  Drops those that need new test machinery, repeat another test, or guard something trivial. For this finding that means
  `fix code`.
- Completion criteria: Add a few such sequences to both input lists. About 10 lines, tests included.
- Execution: planned in `plans/queue/tests-protocol-and-hosts.md`

## cut-wide-character-blanks-left-neighbor.md

- Outcome: `fix spec`
- Assessment: You make the window narrower while a full-screen program shows Chinese, Japanese or Korean text or emoji
  at the right edge. If the program then redraws that line without clearing it first, the second-to-last character on
  the line can go blank. It stays blank until the program draws that spot again. Confirmed. Checked on main
  (`230cbcdb1`) by reading the code, not reproduced. vendor/alacritty_terminal/src/term/mod.rs:1306-1312: a wide lead in
  the last column fails the `wide && column < last` test and falls into the branch meant for spacers, which blanks
  column - 1. Route by resize: the alternate screen does not reflow, and shrink_columns (src/grid/resize.rs:276-288)
  keeps the cut row as is. Route by insert: insert_blank (1670-1695) and insert mode both shift the lead into the last
  column. A program that clears the line or screen first is unaffected, since erased cells carry no flag. Not verified:
  Not executed. Whether any supported agent repaints after a resize without clearing first. Bucket: `other`. `other` is
  right: one cell, repaired by the next full redraw.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add this
  case to the closed list of accepted terminal differences: cutting a wide character can blank its left neighbor until
  the program redraws. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## insert-mode-blanks-character-before-cursor.md

- Outcome: `fix spec`
- Assessment: You are using a program that inserts text into a line using the terminal's own insert mode, and the line
  ends in a Chinese, Japanese or Korean character or an emoji at the right edge. The character just before the insertion
  point disappears from the screen until the program redraws it. Confirmed. Checked on main (`230cbcdb1`) by reading the
  code, not reproduced. vendor/alacritty_terminal/src/term/mod.rs:1565-1576 shifts by swapping from the right, which
  moves the row's old last cell to the cursor with its flags. Traced the finding's example (a, b, wide pair; cursor on
  b): the cursor cell becomes the old spacer and write_at_cursor (1306-1312) blanks a. The two-column case with an odd
  number of columns to the edge gives the same result. insert_blank (1690-1694) blanks the opened cells and is not
  affected. The fuzz list enters insert mode (tests/snapshot_fuzz.rs:57) but only compares copies or looks for panics.
  Not verified: Not executed. Whether any supported agent uses insert mode; full-screen programs mostly repaint instead.
  Bucket: `other`. `other` is right: one character, and it needs an uncommon mode plus an uncommon line.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix spec`.
- Completion criteria: The governing rule states this behavior and why it is accepted or what it really is. Add this
  case to the closed list of accepted terminal differences: insert mode with a wide character at the right edge can
  blank the character before the cursor until the program redraws. No code change.
- Execution: planned in `plans/queue/rules-terminal-and-agents.md`

## delete-characters-overrun-erases-left.md

- Outcome: `fix code`
- Assessment: A program in a terminal asks to delete more characters than are left on the line, a common shorthand for
  deleting to the end. Farhelm also blanks some characters before the cursor. They are missing from the screen, from
  scrollback and from anything you copy until the program redraws the line. Confirmed. Checked on main (`230cbcdb1`) by
  reading the code, not reproduced. vendor/alacritty_terminal/src/term/mod.rs:2021-2047 caps the count at the row's
  width and clears from width - count, which lies left of the cursor once cursor + count exceeds the width. Traced the
  example (ten columns, cursor on the ninth, count 5): columns 6 to 10 are cleared where only 9 and 10 should be.
  insert_blank (1675) and erase_chars (2008) both cap at the row's end. Unlike its sibling findings this needs no wide
  characters, so plain text is affected. Existing tests send a count of 3 and compare copies, so they would not notice.
  Not verified: Not executed. No supported agent is known to send an over-large count. Bucket: `other`. `other` fits:
  display only, no known sender. It is the most worthwhile of the four emulator findings here.
- Decision: One question settled 26 findings: "Should the terminal's keys, links, scrolling and text be right in the
  cases programs really use?" The maintainer chose "Fix all but the four that need a rare mode or a half-erased wide
  character" on 2026-12-24: Those four are added to the written list of accepted differences, so that they aren't
  reported again. A paste in the first moment after a reconnect waits until Farhelm knows how the program wants it. For
  this finding that means `fix code`.
- Completion criteria: Cap the count at the columns from the cursor to the edge, with a test and the matching patch-file
  and vendor README entries. About 40 lines, tests included.
- Execution: planned in `plans/queue/terminal-scrolls-and-draws.md`
