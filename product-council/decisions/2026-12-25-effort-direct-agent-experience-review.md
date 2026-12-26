# Next step for making Farhelm's own agent interface easy to follow

- Outcome: confident
- Reserved: yes, only the maintainer starts, changes direction, pauses, resumes, or finishes an effort
- Asked by: landed-plan review of direct-agent-experience
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree, 2026-12-26

## The question

All remaining visual polish and performance improvements for Antigravity running in Farhelm's own agent interface—the
compact bottom-aligned prompt, adaptive reply table widths, and fast drawing of long conversations—have now landed. The
next planned milestone in this effort, adding experimental Codex support in Farhelm's own interface, is currently on
hold while two prerequisite changes that rework how typed messages and the slash menu behave finish landing. Should the
maintainer continue the effort as planned with no new follow-up items right now, continue and add new follow-up items,
pause the effort, reconsider its direction, or finish it here?

## As the user

Antigravity in Farhelm's own agent interface now has the compact prompt, adaptive tables, structured questions, folded
summaries of tool calls between messages, and fast long conversations. Next I want to try Codex in the same view—and
while Codex is working, I need clear on-screen and screen-reader cues showing that Enter steers the active turn while
Ctrl+Enter queues a message for later, so I do not redirect the agent by accident. Meanwhile, terminal Codex continues
to work.

## Decision

**Confident (advisory; reserved for the maintainer):** Recommend continuing the effort as planned with no new follow-up
items right now. Wait for the prerequisite message-handling and slash-menu changes to finish, and before starting the
Codex work:

- Add a requirement to the upcoming Codex work that the busy prompt clearly shows what `Enter` (steer) and `Ctrl+Enter`
  (queue) do—both visually and to screen readers—since today's empty-area keyboard hint disappears whenever an agent
  reports settings or queued messages.
- Include a check measuring how frequently Codex streams small pieces of output and whether long conversations stay
  responsive while it streams.
- Use the waiting window for a short Mac spot-check of the newly landed Antigravity changes—including VoiceOver,
  divider-drag feel, and whether everyday Mac utilities like launchers or window managers accidentally lock long
  conversations back into drawing every row instead of only visible rows—and fix any real issue found before Codex
  inherits the same view.

_Limits:_ Codex remains in its terminal interface until the prerequisite message-handling changes and the Codex work
land (avoidable in principle, small because terminal Codex works meanwhile and waiting avoids building message handling
twice). Minor polish leftovers from the earlier Antigravity changes stay as they are unless real Mac use surfaces them
(avoidable, small).

## Why

The three landed Antigravity plans completed the visual and speed goals cleanly, and the maintainer already cleared the
post-walkthrough gate for Codex on 2026-12-24. Waiting for `stop-first-then-clear`, `keep-typed-messages`, and
`slash-menu-keeps-the-pick` avoids rewriting Codex's prompt and slash-menu lifecycle. No new effort TODO is needed
because resizing and reading-position questions are deferred pending the Mac spot-check, while the two Codex learnings
(steering/Queue shortcut visibility and chunk-cadence measurement) belong directly inside the held
`plans/queue/direct-agent-codex.md`.

## Where the members differed

In round 1, A and C chose Option A (continue as planned with no new TODOs, updating the held Codex plan with the Queue
shortcut and chunk-cadence check), while B chose Option B (the same, plus capturing a separate resizing and
reading-position TODO). In round 2, B dropped the separate TODO in line with Q2 and Q3 and moved to Option A, while A
and C adopted B's improvements to show both `Enter` and `Ctrl+Enter` (including for screen readers) and to run the Mac
spot-check during the waiting window. Note: Member A reported that while checking facts in git history it briefly opened
part of an earlier unreviewed council record recommending a pause; it did not rely on it, and all three members
independently converged on Option A.

## Members' answers

### A, first answer

#### As the user

I like following an agent in Farhelm's own view, and I'd like Codex there too. Until then Codex works in its terminal,
so I'm not stuck. When it arrives, I'll type while it works and press Enter. I need to see that Enter adds to the
current work and that another key saves the message for later. If I have to guess, I could redirect the agent by
accident.

#### Decision

I recommend that the maintainer continue as planned, with no new TODOs. Before Codex comes off hold, its plan should
require the Queue button to show its shortcut, and include a quick measurement of how finely Codex splits its output.

#### Why

The view is now quick and its planned polish has landed, so a second agent is the natural next step. The prerequisite
plans settle what happens to every typed message, which Codex's steering and queueing depend on. Starting earlier would
mean building that twice.

The shortcut label matters most. The Codex plan defines the keys but doesn't say how a user learns them, and the
existing key hint is hidden when an agent reports settings. The measurement is cheap and shows whether the slower output
case matters for Codex.

The wait also leaves time for the Mac check in Q1. A bad result there should be fixed first, because Codex would inherit
it.

#### What the user would still run into

- Codex isn't available in this view until the earlier plans land. The order is a choice, not fundamental, but the
  terminal version keeps working, so few would be bothered.

#### Doubts

Everyday use might reveal that Antigravity needs more work first. Also, while checking facts I opened part of an earlier
council answer to this question from the repository's history. It was marked as not reviewed by the maintainer and had
been removed from this copy. It recommended pausing. I did not rely on it, but this answer isn't fully blind to it.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I want to follow Codex in the same clear view. While it works, I need to know before pressing a key whether my message
changes the current work or waits until afterwards. Until then, Codex in its terminal does the job.

#### Decision

I recommend that the maintainer continue as planned, with no new TODOs. Before Codex comes off hold:

- Its plan should require the prompt to show what Enter and Ctrl+Enter do while the agent works, even when settings or
  queued messages are showing.
- Its plan should include a measurement of how finely Codex splits its output.
- The Mac check from Q1 should be done, and any real problem it finds should be fixed.

#### Why

The view's planned polish and speed work has landed, and the plans that Codex waits for settle what happens to each
typed message. Starting earlier would mean building that part twice.

The key labels matter most, because guessing wrong could redirect the agent's current work. B is right that Enter needs
explaining as well as the Queue shortcut.

B's separate TODO for resizing and reading position isn't needed yet. Following Q2 and Q3, resizing is tried on a Mac
first, and reading position is left alone. If the drag feels bad, that is the time to write a TODO, with evidence behind
it.

#### What the user would still run into

- Codex stays in its terminal until the earlier plans and its own checks are done. This is a choice about order, not
  fundamental, but few would be bothered because the terminal version works.

#### Doubts

The Mac check could show that this view needs more work first. As I said last round, I saw part of an earlier,
unreviewed council answer to this question that recommended pausing. I haven't relied on it.

#### What changed

I widened the label request to cover both keys, following B. I also made the Mac check a step before Codex comes off
hold, as C suggests, because Codex would inherit any problem. My conclusions on Q2 and Q3 leave nothing that needs a
TODO now.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I want to try Codex in the same interface where I can follow Antigravity’s work. During a turn, I might have a
correction for the current task or an unrelated job for afterwards. I need to know which one pressing Enter will do
before I send anything.

#### Decision

I recommend continuing toward experimental Codex after the prompt-management prerequisites land, subject to the
maintainer’s decision. Capture the resizing and reading-position follow-up separately, and include visible steering and
queue shortcuts plus a streaming responsiveness check in the Codex plan.

#### Why

The maintainer considers the combined Mac walkthrough complete. The latest review records a pause while the other plans
await review and Codex remains held. The substantial improvements to ordinary scrolling and typing support moving
forward once those dependencies are settled.

The existing prompt hint disappears when settings or a queue count are present. Show **Enter to steer** and **Ctrl+Enter
to queue** where the actions are available, including with settings and queued work visible. Make the same distinction
available to screen readers.

Measure the size and frequency of actual Codex updates alongside typing and scrolling during a long reply. That will
tell us whether the remaining repeated work warrants optimization.

I would defer further table-width changes and another agent integration until there is experience with Codex.

#### What the user would still run into

Codex users keep the terminal interface until the prerequisites and launch and recovery checks are complete. That delay
is worthwhile given the consequences of delivering a message to the wrong turn. The remaining performance limits are
covered above.

#### Doubts

Only the maintainer can decide whether the earlier pause should extend beyond these reviews.

Option: B Confidence: confident Limits: small

### B, final answer

#### As the user

I want Codex in Farhelm’s own interface. When I type during a running turn, I need to know whether I am correcting the
current task or saving another task for afterwards. I shouldn't have to discover the difference by sending the wrong
instruction.

#### Decision

I recommend continuing as planned, with no new effort TODOs. Before taking Codex off hold, include visible steering and
queue shortcuts and a streaming responsiveness check in its existing plan.

#### Why

The maintainer considers the earlier Mac walkthrough complete. The prompt-management prerequisites settle what happens
to submitted messages and selected commands. Codex should build on those decisions.

Show **Enter to steer** and **Ctrl+Enter to queue** while those actions are available, including when settings or a
queue count occupy the usual hint area. Convey the same distinction to screen readers.

Measure how frequently Codex delivers output, how much arrives together and whether typing and scrolling stay responsive
in a long conversation. That gives us evidence for deciding whether further streaming work is worthwhile.

Use the waiting period for the Mac check. A common utility disabling the speed improvement would deserve attention
before extending the same interface to another agent.

#### What the user would still run into

Codex remains available through its terminal interface while the prerequisite work lands. Earlier delivery would be
possible at the cost of revisiting prompt handling. The remaining minor table-width and resizing limitations can wait
for real-world evidence.

#### Doubts

The maintainer retains the decision about continuing the effort.

#### What changed

I no longer recommend separate resizing or reading-position work. The focused table test belongs with the landed
rendering work and does not need a new effort TODO. That leaves the existing Codex plan as the next substantial step.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

Antigravity in Farhelm's own interface now has the compact prompt, adaptive tables, questions, folded work, and fast
long conversations. The next big thing I want from this effort is being able to use Codex in the same clean view, with
clear hints for what my keys do—especially since Enter sends a mid-turn steer while Ctrl+Enter queues, and right now
nothing on the prompt would tell me that.

#### Decision

Continue the effort as planned with no new TODOs: wait for the prerequisite prompt-management plans to land, add the
Queue shortcut label and output-chunk cadence check to the Codex plan before unholding it, and use the waiting window
for a quick Mac tryout of the newly landed Antigravity changes.

#### Why

All three remaining Antigravity polish and speed plans landed cleanly and met their targets, validating the effort's
direction. The maintainer already cleared the post-walkthrough gate for Codex on 2026-12-24, and `direct-agent-codex` is
already held behind `stop-first-then-clear`, `keep-typed-messages`, and `slash-menu-keeps-the-pick` so it builds once on
the final prompt-management model rather than being rewritten.

Formally pausing the effort (Option C) is unnecessary because the prerequisite queue already creates a natural window to
try the newly landed prompt, table, and viewport changes on a Mac (including the Q1/Q4 Mac checks) before unholding
Codex. Adding the two small notes directly to `direct-agent-codex` before unholding—making the busy Queue control show
its `Ctrl+Enter` shortcut (and steering behavior) when settings hide the fallback key hint, and checking Codex's
streaming chunk cadence—closes both surfaced gaps cleanly without spawning separate TODOs. The narrow-window table-width
edge case and un-dimmed slash-menu click pause from the other two reports do not warrant new TODOs unless real Mac use
shows they bother people.

#### What the user would still run into

- Codex stays in its terminal interface until the prompt-management prerequisites and the Codex plan land. Nothing
  fundamental requires waiting, though running Codex earlier would force rewriting its prompt handling twice; terminal
  Codex works fine meanwhile, so this is small.
- Minor polish leftovers from the other two reports (a single long early table value holding extra width in narrow
  panes, and the slash menu's 0.4-second post-move click pause having no visual cue) stay as they are unless real use
  turns them up. Both are avoidable and small.

#### Doubts

If the Mac check of the newly landed Antigravity changes turns up a real problem—such as ordinary Mac utilities tripping
the permanent full-render fallback (Q4) or trackpad table panning fighting column holds—the maintainer should fix that
before unholding Codex, since Codex shares the exact same view.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

Antigravity in Farhelm's own interface now has the compact prompt, adaptive tables, questions, folded work, and fast
long conversations. Next, I want experimental Codex in the same view—and while Codex is working, I need clear visual and
screen-reader cues showing that Enter steers the current turn while Ctrl+Enter queues a prompt for later, so I don't
redirect the agent by accident.

#### Decision

I recommend continuing the effort as planned with no new TODOs now: wait for the prerequisite prompt-management plans to
land, add visible and accessible steering/Queue shortcut labels and an output-chunk cadence check to the held Codex plan
before unholding it, and use the waiting window for the Mac spot-check of the newly landed Antigravity changes.

#### Why

All three visual and speed plans for Antigravity landed cleanly, and the maintainer already cleared the post-walkthrough
gate for Codex. Keeping Codex held behind `stop-first-then-clear`, `keep-typed-messages`, and
`slash-menu-keeps-the-pick` avoids implementing Codex's prompt lifecycle twice, while giving a natural window to run the
Mac check (VoiceOver, everyday Mac utilities, divider dragging, and ordinary scrolling/panning) before Codex inherits
the exact same pane.

Because Q2 and Q3 need no follow-up plans right now, there is no resizing or reading-position TODO to capture (unlike
Member B's Option B). Folding the two Codex-specific notes directly into `direct-agent-codex` before unholding—making
`Enter` to steer and `Ctrl+Enter` to queue clear on screen and to screen readers even when settings hide the fallback
hint, and checking Codex's streaming chunk cadence—addresses both learnings cleanly with zero extra TODOs.

#### What the user would still run into

- Codex remains in its terminal interface until the prompt-management prerequisites and the Codex plan land. Avoidable
  in principle, but terminal Codex works fine meanwhile and waiting avoids rework, so this is small.
- Minor polish leftovers from the other two reports (a single long early table value holding width in narrow panes, and
  no visual dimming during the slash menu's 0.4-second post-move click pause) remain unless real Mac use surfaces them.
  Both are avoidable and small.

#### Doubts

If the Mac check reveals a real problem—such as everyday Mac utilities tripping the sticky full-render fallback (Q1) or
bad divider-drag feel (Q2)—fix that before unholding Codex so Codex doesn't inherit it.

#### What changed

Held Option A, `confident`, and `Limits: small`, consistent with holding Option A on Q2 and Q3 (which removes Member B's
reason for Option B). Adopted Member B's helpful detail that the steering vs. Queue shortcut distinction should be
exposed to screen readers as well as visually.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed with the decision and gave no additional reason.
