# Approvals say what's out of view

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/approvals-show-hidden-text` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/approvals-show-hidden-text/` pull requests. If it does not exist,
this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-approvals-show-hidden-text-watchdog.json` in the parent directory of the executing checkout
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

When an agent asks to do something, Farhelm shows an approval card. After this plan the card shows everything the user
is agreeing to, or says what it isn't showing:

- A long command or message in a box says how many more lines it has (`approval-text-box-hides-lines-unmarked.md`).
- A launch that sends the new agent a first message says so in its heading, and a card with more below its visible part
  says so above the buttons (`approval-card-hides-initial-prompt.md`).
- Characters that draw as nothing are spelled out, except the emoji selector inside a real emoji, so a folder or command
  can't hide them. Real emoji keep looking like emoji (`invisible-characters-unescaped-in-approvals.md`).
- A long Hebrew or Arabic message is visible on Linux instead of running outside its box
  (`approval-hides-right-to-left-prompt.md`).

## Acceptance criteria

Hidden lines (`approval-text-box-hides-lines-unmarked.md`):

- A command, message, resume command or wrapper box on an approval card whose text doesn't fit says "N more lines" (or
  "1 more line") beside its label, before the user scrolls or focuses anything. N counts the drawn lines below the
  visible part, so a wrapped line counts once per row.
- Scrolling the box lowers the number, and at the end of the text the marker is gone. A box whose text fits never has
  one.
- A path, name or ID in the card's list of facts that scrolls sideways and doesn't fit says how many more characters
  there are to the right. The From line stays as it is.
- The marker is available to a screen reader together with the name of the box or value it belongs to.
- Neither the marker's appearance nor its change moves the box, the value, the rest of the card or the buttons.

First message (`approval-card-hides-initial-prompt.md`):

- The card and the waiting list head every launch that carries a first message with words that say one is sent. That
  holds for a new session, a copy, a session with the same setup, an existing conversation, and a new sandbox or
  container. A launch without a message keeps today's heading.
- A template card keeps its heading, since saving a template sends nothing. Its message box follows the rules above.
- When the card's scrolling part has more below what is visible, "N more lines" stands directly above the buttons.
- Every card keeps that row's height, blank when nothing is hidden. The row coming or going therefore moves nothing: not
  the buttons, and not the card between its place below the tabs and the whole window.
- In a window too short for the heading, that row and the buttons together, the whole card scrolls, as it does today in
  a window too short for the heading and buttons. The buttons then come after all the text.

Invisible characters (`invisible-characters-unescaped-in-approvals.md`):

- An approval card for a folder, command or message holding a variation selector after an ordinary letter, a Mongolian
  variation selector, or any other character Unicode says to draw as nothing shows it as `<U+…>`.
- "❤️", "1️⃣" and other emoji that carry a variation selector look as they do today. A second selector after the first, a
  text selector (U+FE0E), or one after a character that has no emoji form is spelled out.
- The desktop app and the command line agree on what they spell out.
- The template editor shows a field holding such a character escaped and read-only, as it does for hidden characters
  today, and keeps its raw value.
- A saved template, custom agent, alert setting or effort name that is accepted today is still accepted and still runs.

Right-to-left text (`approval-hides-right-to-left-prompt.md`):

- On Linux, every character of a long Hebrew or Arabic line in an approval card's box, wrapped value or refusal lies
  inside the card's width and can be scrolled to.

## Settled decisions

### The maintainer's

- All four findings share one decision of 2026-12-24, "Always show it or say so": "One rule for all 11: approvals mark
  hidden text (“N more lines”), and warnings name the full consequence." The other seven findings are in other plans.
- The reason: "If you're getting an approval card, the whole point of it is to certify that what you're looking at is
  what you are agreeing with. Having the agreement imply that you're agreeing with something you're not being presented
  makes no sense. That is essentially a false agreement."
- Per finding: "Say how much more there is"; "The same marker, plus “sends a first message” in the heading"; "Reveal
  them except inside real emoji"; "Make the text visible now (about 20 lines, needs a rendering check); proper
  right-to-left wrapping before a Linux release."
- 2026-12-24, on the planning page: the markers are built as sketched there: a count beside a text box's label, a count
  beside a one-line value that is cut off, and a line above the buttons whose space every card keeps, also when nothing
  is hidden.

### Binding repository constraints

- Answers stay pinned and in view (`CONTRACT/agent-cli-approvals.md`; R-AVDHZ has the one exception, a window too short
  for the pinned parts). Moving buttons are their own hazard, so nothing here may move them while a card is up.
- Text about consent reaches assistive technology (`CONTRACT/keyboard-focus.md`, R-R6TZG).
- Only one element draws host text, and one table decides what is escaped, shared with the command line
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, R-BHA03).
- A template with a hidden character is refused at save (`CONTRACT/templates.md`, R-MHSFN). The same per-character test
  guards values that were saved earlier and are checked again before use.
- Changes to vendored GPUI go into the tree and its patch file together (`vendor/README.md`, "GPUI").

### The planner's

- **The number is what is still below, not the total.** It then answers "have I seen it all?" and goes away at the end.
  A fixed total would keep claiming hidden lines after the user read them.
- **The marker never changes the layout it reports on.** Otherwise it could flicker, or flip the card between two places
  without end. For a box it sits on the label row, which is already `flex_none`. For the card's body it is a row of
  fixed height that every card has. For a sideways value it is a slot of fixed width at the right, there while the value
  is too long for its whole line, and blank at the end of the scroll.
- **A window too short for the row scrolls the card as a whole.** Leaving the row out there would keep the buttons
  pinned over text that nothing says is hidden.
- **Lines are measured, not counted from the text.** Hidden height, less the box's own bottom padding, divided by the
  line height and rounded up, ignoring less than one pixel. The body holds rows of different heights, so its number is
  approximate; it is never 0 when a whole row is hidden.
- **Sideways values get the marker too.** The decision says approvals mark hidden text, and one-line paths are where a
  misleading ending can hide. Without it the rule would need an exception. The code that detects a clipped value exists.
- **The per-character test that refuses values stays as it is.** Widening it would make saved agents, templates and
  alert settings invalid that work today. Only what is shown changes, through a function that looks at the whole text,
  since whether a selector belongs to an emoji depends on its neighbor.
- **"Inside a real emoji" means one U+FE0F directly after a base character of Unicode's emoji variation sequences.** For
  the digits, `#` and `*`, only when U+20E3 follows (a keycap). U+FE0E asks for the plain text form, so it is never part
  of an emoji and is always spelled out. Consequence: Japanese and Mongolian text that uses variation selectors for
  letter shapes shows them spelled out, and a template field holding one is read-only until it is replaced. That follows
  from "except inside real emoji".
- **A left-to-right isolate is the "visible now" fix for right-to-left text.** `HostSentence` already does it, so no new
  drawing code is needed. It also names the text for a screen reader. Wrapped lines of a fully right-to-left text then
  stand in reverse order, which is the part left for before a Linux release.
- **Fallbacks.** If the marker needs more than one extra frame to settle, keep it hidden until it has settled: the
  answers are paused for longer than that when a card appears. If the rendering check shows glyphs outside the box even
  with the isolate, fix wrapping for falling x positions in vendored GPUI (`compute_wrap_boundaries` and `paint_line`)
  as its own patch layer. That would also give the proper line order, and the queue item is then deleted instead of
  narrowed.

## Implementation outline

Paths below that don't start with `crates/` are relative to `crates/gui/farhelm-gui/src/`.

**The marker.** `crates/gui/farhelm-gui/src/approvals/card.rs` has the pattern to reuse: `FactLine` reads its scroll
handle after layout (`max_offset`), and `on_children_prepainted` asks for one more frame when the answer changed. Add
one small element for the marker in the components layer, taking the count, the unit (line, character) and the name of
what it belongs to, with its words, hover help and role in one place. `direct_agent/transcript.rs` already says "… N
more lines" for cut-off output; use the same words but don't share code, since that one counts text lines.

- `long_text` becomes an element of its own like `FactLine`, so it can own the scroll handle and draw the marker on the
  label row. `ScrollBox` (`components/scroll_box.rs`) creates its handle privately; give it a builder that takes the
  caller's. Its other users (recipe editor users, the voice message box) don't change.
- `FactLine` replaces its yes-or-no `clipped` with the hidden width as a share of the text's length in characters. The
  slot at the value's right shows a short form ("123 more") and has the full words as its accessible name. Whether a
  value is too long is judged against the whole line, slot included, so that the slot can't cause its own need.
- The body's handle is `state.body_scroll` in `approvals/region.rs`. Draw the body marker's row inside the pinned answer
  part, above the buttons, always and at a constant height; only its words come and go. The region's existing
  measurement (`CardMeasure`) then includes it, and `place` needs no change. `height_tracker`'s doc rests on the fixed
  parts' heights not depending on the cap, which stays true. When the region scrolls as a whole, the body has its full
  height and the row is blank.

**Headings.** `summary` in `approvals/model.rs` is the single source for the card's heading and the waiting list. Add a
helper that returns an action's first message, used by both `summary` and the box in `facts`. The message is in
`LaunchWithPrompt` and optionally in `LaunchWithAgentWrapper`, `LaunchWithConversation` and `LaunchEnvironment`.
Suggested words: today's heading followed by "and send it a first message". An empty optional message counts as none.

**Escaping.** In `crates/farhelm-proto/src/text.rs`, keep `is_presentation_unsafe` and add a function over a whole
string that yields the positions to show escaped: everything the old test names, plus U+180B to U+180D, U+180F, U+2065,
U+FFF0 to U+FFF8, U+E0080 to U+E0FFF and U+FE00 to U+FE0E always, plus U+FE0F unless it is inside a real emoji as
defined above. With today's table that is all of Unicode's `Default_Ignorable_Code_Point`. `escaped_units`, and so
`escaped`, build on it. The base test is a small table in that file or the approach in
`vendor/alacritty_terminal/src/term/mod.rs` (`emoji_variation_base`: the `unicode-width` crate plus eight exceptions);
take whichever matches Unicode's list exactly, and pin it with a test.

Then move the places that show text and ask character by character to the new function: `safe_cell` in
`crates/farhelm/src/render.rs`; in the GUI crate `launcher/view/shown_text.rs` (its spelling must still read back to the
same text), `direct_agent/slash.rs`, `direct_agent/transcript.rs` (first prompt line), `components/copy_field.rs`,
`session_pane/details.rs`, and the template editor's `read_only` checks in `templates/fields.rs` and
`templates/editor.rs`, which decide whether a field is shown escaped. In `shown_text.rs`, `unspell` has to accept the
added characters. The places that refuse or strip keep the old test: `launcher.rs`, `custom_agents.rs` and `ntfy.rs` in
`farhelm-proto`, the effort argument in `crates/farhelm/src/main.rs`, the supervisor's elicitation and hook-report
checks, and the helm's logs, output excerpts and stripping filters. Correct the comments that now say too much:
`is_presentation_unsafe`'s and `escape_for_log`'s (`crates/farhelm-helm/src/agent_requests.rs`), which call the old set
the one every surface shows by, and `visible`'s in `crates/gui/farhelm-grid-model/src/link_disclosure.rs`, which says
that variation selectors stay readable. The test `identities_that_differ_invisibly_render_differently` in
`crates/farhelm-desktop/src/local_host.rs` assumes ordinary escaping leaves a selector alone; give it the new premise.

**Right-to-left.** On approval cards, draw each box line, wrapped value and refusal as a `HostSentence` holding only
that host value, with an ID per line, inside the wrapper that sets its face and minimum height today. `lead_note` in
`card.rs` already draws one. An empty line stays a plain spacer. `host_text.rs` gains no helper, and one-line labels
keep `element`, which relies on their own direction.

New persistent state: none. No wire or protocol change.

Out of scope: a visible scrollbar; permission requests in Farhelm's chat view; right-to-left wrapping elsewhere
(notices, session titles, deletion reasons, launch progress); withholding Allow until the user has scrolled; docs pages.

Size: one new marker element, one text function with its callers moved over, and a few card values drawn with an
existing element.

## Pull requests

1. **`plan/approvals-show-hidden-text/01-mark-hidden-lines`**, `fix(gui): say how much text an approval box hides`
   - Finding: `approval-text-box-hides-lines-unmarked.md`.
   - Does: the marker element, `ScrollBox`'s handle builder, the marker on text boxes and on sideways values.
   - Rules: R-NXJE0.
   - Tests: in `approvals/region_tests.rs`, a box with a long message shows the right count, counts wrapped rows, drops
     as it scrolls, vanishes at the end, and leaves box and buttons in place; a box with only its padding out of view,
     and a short one, show none; a long path shows its character count and keeps its width while it scrolls; a path that
     fits the whole line but not the line less the slot shows none; the marker's accessible name. Extend
     `long_boxes_give_way_before_the_body_scrolls_and_then_the_answers_stay`: a box squeezed smaller hides more lines.
   - Also: changelog fragment (`fixed`), goldens published, with a scene that shows the marker on a box and on a
     sideways value, the user-facing text review.
2. **`plan/approvals-show-hidden-text/02-name-first-message`**, `fix(gui): say when an approval sends a first message`
   - Finding: `approval-card-hides-initial-prompt.md`.
   - Does: the headings and the marker row above the buttons.
   - Rules: R-2Q33Z, R-ZGZWJ, R-AVDHZ, R-83KZX.
   - Tests: in `approvals/model_tests.rs`, every prompt-bearing action with and without a message, heading and
     waiting-list words alike. In `approvals/region_tests.rs`, over `every_kind()` at the existing pane sizes: an
     overflowing body has the marker inside the region, directly above the buttons; a fitting one has none; the buttons
     don't move while the body scrolls to its end. A pane whose fixed parts fit without the row but not with it, and
     whose body fits only in the whole window, keeps one placement over successive frames. A window that fits the
     heading and buttons but not the row scrolls as a whole. Keep
     `every_kind_keeps_its_heading_and_answers_inside_the_region_at_the_old_pane_widths` passing with the longer
     headings.
   - Also: changelog fragment (`fixed`), goldens, the user-facing text review.
3. **`plan/approvals-show-hidden-text/03-reveal-invisible-characters`**,
   `fix: spell out invisible characters in shown text`
   - Finding: `invisible-characters-unescaped-in-approvals.md`.
   - Does: the text function and the callers that show text.
   - Rules: R-07RYQ, R-99X1Y, R-7CNC8, R-FFS9P, R-MHSFN, R-FW5K0.
   - Tests: in `farhelm-proto/src/text.rs`, each added range, U+FE0F after a letter and after an emoji base, U+FE0E
     after an emoji base, a digit with and without U+20E3, a doubled selector, and one at the start of a string; the
     refusal set is unchanged (`the_unsafe_set_is_exactly_the_documented_families`). In the GUI, a card for a command
     with a hidden selector shows it, and the spoofing test in `host_text.rs` gains these characters. `shown_text.rs`
     round-trips them. A template field and a template name holding one are shown escaped and read-only and keep the raw
     value through an unrelated save, while one holding "❤️" stays editable. The CLI cell escapes them.
   - Also: changelog fragment (`fixed`).
4. **`plan/approvals-show-hidden-text/04-show-right-to-left-text`**,
   `fix(gui): keep right-to-left text inside approvals`
   - Finding: `approval-hides-right-to-left-prompt.md`.
   - Does: draws the cards' wrapping host values as `HostSentence`s.
   - Rules: R-V21EK, R-R42A3.
   - Tests: beside the existing real-shaper tests in `host_text.rs` (`linux_text_system`, `draw_real`), a long Hebrew
     and a long Arabic line in a narrow box, with every glyph inside the box and more than one row drawn. First show
     that the test fails without the isolate. On a card, box lines, wrapped values and a refusal are exposed by their
     escaped text. Look at one rendered card as well: that is the rendering check the outcome asks for.
   - Bookkeeping: the outcome is partly done, so narrow the queue item and its index line instead of deleting them. What
     remains is proper line order for wrapped right-to-left text, there and in the other wrapping places listed under
     "Out of scope", before a Linux release. The archived outcome says the same.
   - Also: changelog fragment. No Linux app is released, so its kind is `none` with that reason, unless the check shows
     that macOS was affected too; then `fixed`.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-J2DEK (`CONTRACT/agent-cli-approvals.md`): the request region keeps its height cap, with header and answer bar in
  view.
- R-P3E9Z, R-AX2C9 (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`): the fixed parts stay while boxes and then the
  body give way.
- R-3PVQA (`CONTRACT/agent-cli-approvals.md`), R-CA3FM (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`): the From
  line keeps its shortened title and ID.
- R-V4DS0, R-6DGH0 (`CONTRACT/agent-cli-approvals.md`): the marker's words stay apart from the agent's text; the
  answers' pause doesn't change.
- R-PQBQ7 (`CONTRACT/agent-cli-approvals.md`): a launch card shows the full commands and the full conversation ID, and a
  window unable to show that ID cannot approve.
- R-R6TZG, R-W4PPP (`CONTRACT/keyboard-focus.md`): consent text reaches assistive technology, and every scrollable
  region is keyboard-reachable.
- R-BHA03 (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): one element draws host text, one table shared with the
  CLI.
- R-3K9DF (same file): an escaped spelling never becomes a saved value.
- R-51AQN (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): a command name shown escaped still reads back to its
  raw name when sent.
- R-TVR0D (`CONTRACT/direct-agents.md`): all text in the chat view is escaped, so it gains the added characters too.
- R-ZTSHZ (`CONTRACT/security.md`): identity labels also show spaces and never look alike.
- R-NJES0, R-ZXHK1 (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): the marker, as a component, requires its
  label, hover help and role, and has a golden screenshot.
- R-MHSFN (`CONTRACT/templates.md`), R-FW5K0 (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): which
  characters a template save refuses and which forms are declined doesn't change, only the wording (see below).
- R-C4JRZ, R-YQCPT (`CONTRACT/session-creation.md`): a template's first message with hidden characters, the added ones
  included, is shown escaped and read-only and keeps its raw value; in the launcher's editable command fields a
  spelled-out character stands for that character, the added ones included.
- R-48XTJ (`INTERNALS.md`): no per-agent branch in the heading or marker code.

### Must change

- **R-NXJE0**, `CONTRACT/agent-cli-approvals.md`, PR 1. Confirmed by the maintainer: the outcome
  `approval-text-box-hides-lines-unmarked.md` names this rule and the behavior.
  - Current summary: "On a card, identifiers stay on one line and scroll sideways, URLs and permission flags wrap in
    full, and long texts get bounded scrollable boxes (list in detail)."
  - New summary: "On a card, identifiers stay on one line and scroll sideways, URLs and permission flags wrap in full,
    and long texts get bounded scrollable boxes (list in detail). A box or a sideways-scrolling fact that doesn't fit
    says how much more there is."
  - Current detail: "… Commands, prompts, resume commands and wrapper text each get a bounded, keyboard-scrollable box
    that keeps all of their text."
  - Added detail: "A box with lines below its visible part says how many ("N more lines", wrapped rows counted), and a
    fact whose value runs past its right edge says how many more characters. The From line isn't a fact and has no
    marker (R-3PVQA). The marker counts down as the user scrolls and is gone at the end. It never moves the card's
    answers. Why: an approval certifies that the user agrees to what they are looking at, so text out of view must not
    go unsaid."
- **R-2Q33Z**, `CONTRACT/agent-cli-launch.md`, PR 2. Confirmed by the maintainer: the outcome
  `approval-card-hides-initial-prompt.md` names this rule and the behavior.
  - Current summary: "A create's or template's approval card shows the full escaped prompt in a scrollable block."
  - New summary: "A create's or template's approval card shows the full escaped prompt in a scrollable block, and a
    launch that sends one says so in its heading."
  - Current detail: "Both prompt-bearing cards, a launch with a prompt and a template with a prompt, render the full
    message escaped in a scrollable multiline block."
  - Added detail: "The heading of a launch that sends a first message says that it does, on the card and in the waiting
    list. A template's heading doesn't, since saving it sends nothing. A message further down the card is announced by
    the line above the answers (`CONTRACT/agent-cli-approvals.md`, R-ZGZWJ)."
- **R-ZGZWJ**, `CONTRACT/agent-cli-approvals.md`, PR 2. Confirmed by the maintainer: "approvals mark hidden text (“N
  more lines”)", and the same outcome's "The same marker".
  - Current summary: "Text boxes shrink to about two lines before the fact list scrolls; other requests scroll in their
    own list of about three headers below the card; a late-answer notice stays above it."
  - New summary: "Text boxes shrink to about two lines before the fact list scrolls, and a card with more below its
    visible part says about how many lines directly above the answers (not when the region scrolls as a whole, R-AVDHZ);
    other requests scroll in their own list of about three headers below the card; a late-answer notice stays above it."
  - Added detail: "That line is pinned with the answers. Every card keeps its height, blank when nothing is hidden, so
    it never moves the answers or the region. When the region scrolls as a whole (R-AVDHZ) it is blank too: the answers
    then come after all of the card's text."
- **R-AVDHZ**, `CONTRACT/agent-cli-approvals.md`, PR 2. Follows from the same outcome: the row joins the pinned parts,
  since pinned answers without it would leave hidden text unsaid. The summary stays.
  - Current detail: "Too little room means less than the pinned header and answer bar need; the region may then cover
    the session chrome. A viewport shorter than those pinned controls is the one exception to keeping them pinned: …"
  - New detail: "Too little room means less than the pinned header, the line above the answers (R-ZGZWJ) and the answer
    bar need; the region may then cover the session chrome. A viewport shorter than those pinned parts is the one
    exception to keeping them pinned: …"
- **R-83KZX**, `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`, PR 2. Follows from the settled decision. The summary
  stays.
  - Added detail: "The line above the answers that says how much more there is counts toward this minimum on every card,
    blank or not, so that its coming and going can't move the region."
- **R-07RYQ**, `CONTRACT/security.md`, PR 3. Security-critical; confirmed by the maintainer: the outcome
  `invisible-characters-unescaped-in-approvals.md` names this rule and the behavior ("Reveal them except inside real
  emoji").
  - Current summary: "Host-supplied text the GUI shows outside a terminal is escaped so invisible and direction-changing
    characters are visible, accessible names included; raw terminal output is exempt, a directly integrated agent's
    transcript is not."
  - New summary: the same, with "(the emoji selector inside a real emoji excepted)" after "characters are visible".
  - Added detail: "Every character Unicode says to draw as nothing (`Default_Ignorable_Code_Point`) is spelled out,
    variation selectors included. Exception: one emoji selector (U+FE0F) directly after a character that Unicode lists
    with an emoji variation (a digit, `#` or `*` only as part of a keycap) is left alone, since it is part of an emoji
    the user sees. Two values that differ only in such a selector can therefore look alike."
- **R-99X1Y**, `crates/gui/farhelm-gui/src/components/INTERNALS.md`, PR 3. Follows from the settled decision.
  - Current summary: "The escape table lists Unicode's whole format category; the terminal-link disclosure uses it too."
  - New summary: "The escape table lists Unicode's whole format category and its other characters that draw as nothing,
    with R-07RYQ's emoji exception; the terminal-link disclosure uses it too. Checks that refuse a value use the
    narrower per-character test."
  - New detail: "Whether a selector belongs to an emoji depends on the character before it, so showing text needs the
    whole string. Refusals keep the per-character test because it also judges values saved earlier: widening it would
    make saved agents, templates and settings unusable."
- **R-7CNC8**, `CONTRACT/agent-cli-core.md`, PR 3. Wording only; the cleaning keeps the narrower test and doesn't
  change.
  - Current summary, in part: "removes characters that must not be shown as themselves"
  - New summary, in part: "removes control and invisible formatting characters (variation selectors stay)"
- **R-FFS9P**, `CONTRACT/templates.md`, PR 3. Wording only: what is shown escaped and what a save refuses are no longer
  the same characters. The summary stays.
  - Added detail, after the sentence that starts "In every template editor text field": "The characters R-07RYQ spells
    out beyond control and format characters, such as variation selectors, are shown the same way, but R-MHSFN doesn't
    refuse them."
- **R-MHSFN**, `CONTRACT/templates.md`, PR 3. Wording only; what a save refuses doesn't change.
  - Current summary, in part: "cannot contain control or invisible formatting characters; saving one is refused"
  - New summary, in part: "cannot contain control or invisible formatting characters (variation selectors are allowed;
    detail); saving one is refused"
  - Added detail: "The refusal uses the narrower per-character test
    (`crates/gui/farhelm-gui/src/components/INTERNALS.md`, R-99X1Y). Variation selectors, and the few other characters
    that R-07RYQ spells out and this test doesn't name, can be saved, and the editor shows them escaped and read-only
    (R-FFS9P)."
- **R-FW5K0**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 3. Wording only; which forms are declined
  doesn't change. The summary stays.
  - Current detail, in part: "and a text default with characters that display would hide or escape (R-07RYQ), which the
    user would send without having seen them."
  - New detail, in part: "and a text default with control, direction-changing or invisible formatting characters, which
    the user would send without having seen them. The further characters that R-07RYQ spells out, variation selectors
    among them, don't make a form unsupported."
- **R-V21EK**, `crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 4. Follows from the settled decision.
  - Current summary: "A host value drawn alone is its own text element; a `HostSentence` puts each host value in a
    left-to-right isolate."
  - New summary: "A host value drawn alone is its own text element, or a `HostSentence` of its own where it wraps on an
    approval card or a directly integrated agent's surface draws it (R-67S0N); a `HostSentence` puts each host value in
    a left-to-right isolate."
  - Current detail, in part: "A host value drawn alone is its own text element." New: "A host value drawn alone is its
    own text element, or a host sentence of its own in the places the summary names."
  - Added detail: "An approval card's wrapping values need the isolate: without it, Linux draws a wrapped right-to-left
    line outside its box. Accepted until the desktop app ships for Linux: the wrapped lines of a right-to-left text
    stand in reverse order."
- **R-R42A3**, `CONTRACT/keyboard-focus.md`, PR 4. Follows from the change: a `HostSentence` has an accessible name, so
  the known gap shrinks.
  - Current detail, in part: "values that wrap or are drawn as a chip (names, titles, a link's URL, permission flags,
    and choices such as the agent, the model or a template's permission mode; …), the text inside the command, resume
    command, wrapper and prompt boxes (only each box's label is exposed), the fixed notes, and the reason an answer was
    refused."
  - New detail, in part: "a template's permission mode, which is drawn as a chip (rows in Farhelm's own words and a
    launch's Permissions row are exposed), the field name of a value that wraps (the value itself is exposed), and the
    fixed notes."

### Concern answers

- R-3BX7G (wire): no. No message or stored launch changes; `farhelm-proto` gains only a text function.
- R-6D400 (running hosts, snapshots): no. Neither host reads this code.
- R-RDJKN (release site, feedback): no.
- R-ZM4W8 (persistence): no. The refusal test for saved values is deliberately left alone, so nothing stored is read
  differently.
- R-QMPWJ (running sessions): no. Checkpoint validation of an agent's form defaults uses the unchanged refusal test.
- R-C5698 (installer, updater): no.
- What an older or newer component sees: no, as for R-3BX7G.
- What survives a restart: no.
- Installer, updater, Mac bundle or release site layout: no.
- Command line surface agents are taught, or what an agent sees: yes, slightly. Command line output spells out more
  characters. Contract: R-BHA03. No command or flag changes.
- Outbound connection, credential flow, trust decision, destructive action: yes. It changes what the user is shown when
  approving an agent's request, not what an approval allows. Contracts: `CONTRACT/agent-cli-approvals.md` and
  `CONTRACT/security.md`.
- Per-harness or per-provider branch: no.

### Routing

```
scripts/spec-for crates/gui/farhelm-gui/src/approvals/card.rs crates/gui/farhelm-gui/src/approvals/model.rs \
  crates/gui/farhelm-gui/src/components/scroll_box.rs crates/gui/farhelm-gui/src/host_text.rs \
  crates/farhelm-proto/src/text.rs crates/farhelm/src/render.rs \
  crates/gui/farhelm-gui/src/launcher/view/shown_text.rs crates/gui/farhelm-gui/src/session_pane/details.rs \
  crates/gui/farhelm-gui/src/components/copy_field.rs crates/gui/farhelm-gui/src/direct_agent/slash.rs \
  crates/gui/farhelm-gui/src/templates/fields.rs crates/gui/farhelm-gui/src/templates/editor.rs \
  crates/gui/farhelm-grid-model/src/link_disclosure.rs crates/farhelm-desktop/src/local_host.rs \
  crates/farhelm-helm/src/agent_requests.rs
scripts/spec-for --part agent-cli-approvals
scripts/spec-for --part agent-cli-launch
scripts/spec-for --part security
scripts/spec-for --part templates
scripts/spec-for --part agent-cli-core
scripts/spec-for --part keyboard-focus
```

## Release note

No release note needed.
