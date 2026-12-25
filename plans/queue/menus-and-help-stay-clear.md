# Menus, help and small texts are right

Hover help in the sidebar no longer covers a menu you have open, a menu closes wherever you click outside it, and links
near the window's edge open at fractional display scaling. Short texts and hints say what is true, and a tunnel's error
message stays until something replaces it.

## Goal

- At any display scaling, a link preview or other pop-up that Farhelm shifts to keep it inside the window ends inside
  the window's content area. A click on a link whose preview is in plain view is not refused with advice to enlarge the
  window.
- With a session's menu open and its row scrolled out of the list, a click on a control just outside the list runs the
  control and closes the menu, also where the row's hidden menu button lies.
- With a menu, anchored question or pop-up panel open beside the sidebar, the help of a visible sidebar row, mark, host
  or heading is not drawn over it, whether the pointer or keyboard focus brought it up. The help shows above or below
  instead, or stays away while that would cover the open one too.
- After a failed feedback send, nothing in the dialog claims that nothing was sent. The Close and Cancel hints say
  "Close without sending" only while that is true.
- The permission help's text names your own always-allow answers among what can loosen a mode, and words YOLO as how
  Farhelm treats the launch. The marks on a session's row show that text whole.
- Keyboard shortcuts says that a bare digit adds a numbered template only before you start typing a name.
- The tunnel list says that open tunnels pause while the host is offline.
- Cancelling the tunnel warning leaves an earlier tunnel error on screen. It goes when a new open is really sent.
- The screenshot batch's scenes wait for words and elements that the app shows today.

## Outcomes

- `fractional-scaling-refuses-links-at-edge.md` (`fix code`): round the popover inward and clamp it on the device-pixel
  grid. The alternative is one device pixel of tolerance in the fit check. PR 1.
- `menu-stays-open-over-scrolled-away-row.md` (`fix code`): exempt only the visible part of the row, with a test. PR 2.
- `sidebar-help-covers-open-menu.md` (`fix code`): apply the check that list help already uses to sidebar help, with a
  test. **Size gate:** over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal
  or the changelog fragment), execution blocks and brings the item back to the maintainer. PR 3.
- `trailing-tunnel-open-clears-failures-before-consent.md` (`fix code`): clear the old failures in `send_open`, when the
  open is really sent, instead of at the click. **Size gate:** over about 100 lines, counted as in the item above,
  execution blocks and brings the item back to the maintainer. PR 4.
- `trailing-tunnel-list-offline-note-contradicts-r-psnsb.md` (`fix code`): reword the note, for example "Open tunnels
  pause while the host is offline and work again when it returns". PR 4.
- `feedback-failure-claims-nothing-sent.md` (`fix code`): drop the note or reword it to "Sending failed", for every
  failure. The alternative keeps "Nothing was sent" only for failures known to happen before the send. PR 5.
- `trailing-feedback-close-tooltip-after-sent.md` (`fix code`): choose the header tooltip by phase, as the footer button
  does, together with the item above. PR 5.
- `trailing-permission-help-omits-always-allow-and-yolo-claim.md` (`fix code`): restore the two points in the help and
  align the stale test copies. The alternative changes the two rules instead. PR 6.
- `trailing-shortcuts-dialog-launch-sequence-digits.md` (`fix code`): say that a digit adds a numbered template only
  before a word is started. Needs the user-facing text review. PR 7.
- `trailing-screenshot-scenes-stale-5669-waits.md` (`fix code`): update the waits to the current wording. The
  alternative waits on element ids where they exist. PR 8.

The line counts in the other eight entries are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- The terminal's keys, links, scrolling and text are made right in the cases programs really use (PR 1).
- Stray input is ignored everywhere, following the council's opinion (PR 2).
- Every message that says something untrue gets the smallest correction that makes it true. Most change only words (PRs
  4 to 7).
- Faults in the maintainer's own tools are fixed when they give a wrong result (PR 8).
- Recorded without asking, because existing rules already say it: `sidebar-help-covers-open-menu.md` and
  `trailing-tunnel-open-clears-failures-before-consent.md`.

By the planner:

- PR 1 clamps the placement and leaves the fit check strict. That check decides whether a click on a link counts, so
  loosening it would touch a safeguard for a drawing fault.
- PR 3 also changes three rules by a few words each. Two product rules place sidebar help beside the sidebar without
  naming what may be open there. The internal rule says that help "moves above or hides", but the check that list help
  uses, and that the outcome extends, also tries below.
- PR 3 covers only help placed beside the sidebar. The finding also mentions ordinary help above or below a control; the
  outcome doesn't ask for that. Questions drawn in the page, such as Replace's on the interrupted-session card, are not
  pop-ups, and list help doesn't check them either.
- PR 5 drops the note after a failure. The dialog already says "Couldn't send feedback: …" above it, so a second
  "Sending failed" would only repeat that.
- PR 5 gives the footer's Cancel the same hint as the header's Close. Both would otherwise still claim "without sending"
  after a failure.
- PR 6 restores the older words for both points. The copies in `layers/tooltip_tests.rs` and the golden scene already
  name the always-allow answers and say "can loosen it", so the restored help agrees with them there. The golden scene's
  other sentences stay older sample text for layout, and neither copy mentions YOLO. No reference picture changes.
- PR 6 leaves how the launcher draws this help alone. Its `?` button uses the short form, which is cut at eight lines,
  so a long help may end before the caveat there, as it may today. The outcome asks only for the words.
- PR 7 changes one row's name. The keys column stays short.
- PR 8 updates words to words, except one wait whose text no longer exists on the page and which uses the element's id.
- Only fixes in the same file share a PR, so two very small ones stand alone.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/` unless they start with another top-level directory.

### PR 1: a shifted pop-up ends inside the window

`popover_origin` in `layers.rs` keeps a pop-up inside the content area. `PlacedPopover::prepaint` then rounds the offset
to a whole logical pixel, and GPUI's `Window::layout_bounds` snaps it to a device pixel. Either step can move the right
or bottom edge past the area by less than a pixel, and `fits` in `terminal/disclosure.rs` refuses the link.

Add one pure helper beside `popover_origin` that takes, for one axis, the wanted offset, the base it is added to, the
size, the area's range and the scale. It is one clamp:

- lowest: the first device pixel at or after the area's start, less the base;
- highest: the last device pixel at or before the area's end, less the size and the base. The numbers are `f32`: if the
  far edge, computed as `fits` computes it, still compares as past the area, take one device pixel less;
- result: today's rounded offset, snapped as `Window::pixel_snap` does, then `.min(highest).max(lowest)`. The start wins
  for a pop-up as large as the area, as in `popover_origin`.

Use it for both axes in both branches of `prepaint`; the second has no base, so pass zero. A pop-up that wasn't at an
edge keeps its place.

Not built: a tolerance in `fits`, a change in GPUI, or the same step for tooltips and pills, which nothing checks with
`fits`.

Tests in `layers_tests.rs`, on the helper, since no test window reports client decorations:

- The finding's case (scale 1.25, area right 1179, base 20.8, width 401.6) ends at or before 1179. The rounded offset
  alone ends at 1179.2, which the test shows as its premise.
- All widths of a run of device pixels, at 1.25, 1.5 and 1.75, end inside. So do the same heights at the bottom edge.
  Run it for an area inside a window frame and for one flush with the window, as when maximized: only the second needs
  the extra device pixel.
- A pop-up away from the edges gets the offset it has today, at 1 and at 1.25.

Add the second test to `enforced_by` of R-7RPY1 and R-E8249.

Rules: R-7RPY1, R-E8249, R-MRDFC, R-Z0P6X.

### PR 2: a click on a hidden menu button closes the menu

`close_on_outside_press` in `layers.rs` spares a press inside the anchor's full bounds, so that the menu's own button
can toggle it. `Anchor` also records the part its clip leaves visible (`Anchor::visible`). Carry that cell in
`Kind::Popover` beside `anchor`, set it in `Anchor::kind`, and give it to both callers instead of the full bounds: the
drawn surface's listener and the one `PlacedPopover::paint` installs while a capped layer is hidden. No visible part
means no exemption. Placement goes on using the full bounds. Correct the doc comment of `close_on_outside_press`.

The layers module already uses two modules it doesn't declare: add `crates/farhelm-proto` and
`crates/gui/farhelm-gui/src/session_list` to `depends` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`.

Not built: closing the menu when its row scrolls away. R-SH3DN keeps a menu open when its row only moved.

Tests in `layers_tests.rs`: an anchor in a clipped box, with a second control outside the box over the anchor's hidden
part. With the popover open and the anchor scrolled there, a press on that control runs it and closes the popover. With
the anchor partly in view, a press on its visible part still toggles the popover closed and doesn't reopen it.

Rules: R-RWZ0K, R-SH3DN, R-MRDFC, R-0R196, R-KB711.

### PR 3: sidebar help leaves open menus alone

`HelpEdges::place` in `layers/beside.rs` handles sidebar, rail and list help in one arm. List help goes through
`keep_clear`, which tries ordinary placement and otherwise draws nothing in that frame. Sidebar help
(`HelpPlacement::Beside`) falls to the last arm, which returns the place unchecked. Send it through `keep_clear` too, so
that only the rail keeps its own arm. Keyboard focus and the pointer share this placement. The panels it checks include
anchored questions, the notification list and the rail's notices, not only menus. Extend `keep_clear`'s doc comment, and
the "Beside" and "Fallback" points of the module docs. In the docstring of `HoverHelp::beside` (`components/mod.rs`),
add after "Ordinary placement takes over if the edge or the room beside it is missing." the sentence "An open popover
keeps its space (R-3Q60E)."

Test in `session_list/menu_tests.rs`: open a row's menu, rest the pointer on the same row past the hover delay, then on
the row below. The help card, if drawn, doesn't intersect the menu, and the menu stays open. Assert for the first row
that the summary help is showing, so that the test can't pass without help. Without a menu, the card is beside the
sidebar.

`HelpEdges::place` is private to its file and `keep_clear` doesn't change, so neither gets a test of its own. Keep the
test short: the rule edits and comments alone take about 45 lines of the size gate.

Add the test to `enforced_by` of R-3Q60E, R-N5WFK and R-2XVX8, and make the three rule edits under `### Must change`.
The plan's report names what stays open: ordinary help, above or below its control, can still cover an open menu.

Rules: R-3Q60E, R-N5WFK, R-2XVX8, R-WN3S5, R-73T0V, R-CXNA1, R-2VKQY.

### PR 4: tunnel messages

Both in `terminal/tunnels.rs`.

- `Tunnels::open` starts with `set_failures(Vec::new(), cx)`. Move that line to the start of `send_open`, where the
  command is sent. Cancel, Escape, a refused consent save and a warning that couldn't open never get there, so they
  leave the old message. A busy refusal replaces it, as today.
- The list's second line becomes "Open tunnels pause while the host is offline and work again when it returns".

Not built: a different note while the host is offline.

Tests in `terminal/attached/tests.rs`, following
`with_consent_a_cmd_click_opens_at_once_and_a_refusal_shows_until_dismissed`: an open is refused, then consent is
withdrawn and the resulting read answered. Cmd-click and Cancel keep the message. Cmd-click and Allow keep it until the
consent save is stored and the open is sent, which removes it. Add the first half to `enforced_by` of R-G4KWT. For the
note, extend `the_pill_opens_its_list_and_escape_returns_focus_where_it_was` with the text.

Rules: R-G4KWT, R-14Z7Z, R-97RYH, R-CJBKS, R-PSNSB, R-SGXW9, R-C5RDQ.

### PR 5: the feedback dialog after a send

In `FeedbackDialog::render` (`feedback.rs`):

- `Phase::Failed` gets no footer note. The comment above the footer's `match` becomes: "Only editing has a note, and not
  while a send is out: whether it arrived is what the user is waiting to learn. A failed send may still have arrived
  (R-37910), so nothing here says that it did not."
- One value holds the hint for closing: "Close without sending" while the phase is `Editing` and no send is out,
  otherwise "Close this dialog". The footer button and the header's close control both use it. Both controls are
  disabled while a send is out; whether a disabled one still shows its hint was not checked.

Not built: telling failures before the send from those after it.

Tests in `feedback/tests.rs`: `a_failed_send_says_so_and_keeps_the_text_for_a_retry` expects no "Nothing was sent" after
either failure; correct its doc comment. A test for both controls' hints while editing, after a failure and after a
success.

The module that owns `feedback.rs` doesn't declare all that its files already use. Complete its manifest in
`crates/gui/farhelm-gui/src/desktop/CONTRACT.md`:

- `depends` gains `crates/farhelm-helm-client`, `crates/farhelm-proto`, `crates/gui/farhelm-gui/src/harness` and
  `crates/gui/farhelm-gui/src/hosts`. `welcome/content.rs` uses the last two.
- `wire_depends` becomes
  `["crates/farhelm-helm","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/ui_channel","website"]`.
  The dialog posts to the helm's feedback route and shows its errors (R-AMY06, R-ZHYZF), and writes the remembered
  contact as a preference (R-0SDB4, R-ZV6NH). `announcements.rs` reads and marks announcements (R-6EZS5). These are all
  the helm routes that the module's files call.

Rules: R-MQZ1J, R-37910, R-AMY06, R-ZHYZF, R-964CS, R-KJ5VF, R-4J7VJ.

### PR 6: the permission help

In `permission_help` (`permission/words.rs`):

- YOLO's explanation: "YOLO: Farhelm treats this launch as bypassing approval and sandbox checks".
- The caveat: "Farhelm starts the agent with this mode, but can't guarantee what it allows once it's running. Your own
  allow rules, hooks, plugins, always-allow answers, sandbox settings or switching modes inside the session can loosen
  it, and agents change between versions. See "About permission modes" in the docs."

The function feeds the marks on a session's row, the launcher's `?` button and, through `guarded_permission_help` in
`launcher/words.rs`, the help of the launcher's Guarded choice and its search result. All of them get the new caveat.
`session_list/row_marks_tests.rs` pins both texts: update its `CAVEAT` and the YOLO line, and any launcher test that
spells the caveat out. The copies in `layers/tooltip_tests.rs` and `goldens/foundations.rs` agree with the restored
point, as "Decisions already made" says, so leave them.

The harness module, which owns `permission/words.rs`, already uses `crates/farhelm-proto/src/gui_api` without declaring
it. Add it to `depends` in `crates/gui/farhelm-gui/src/harness/CONTRACT.md`.

Rules: R-X68AF, R-PE5YE, R-5TBDD, R-01W00.

### PR 7: the shortcut list

In `shortcuts.rs`, "In a sequence: add a numbered template" with the keys "1–9, 0" becomes "In a sequence: add a
numbered template before typing a name". The next row already says "while typing". Update `shortcuts/tests.rs`, and look
at the dialog once at its smallest width, because the name is longer.

Rules: R-93XYS, R-8SP9C.

### PR 8: the screenshot scenes

In `docs/gpui/screenshot-scenes.json` only. This is the list for the maintainer's comparison pictures of the app. It is
neither a docs page nor a scene under `scripts/docs-shots/`, and nothing is published from it.

| Old wait                                            | New wait                                                                   | Scenes                                |
| --------------------------------------------------- | -------------------------------------------------------------------------- | ------------------------------------- |
| Removes the session and its state                   | Remove this session                                                        | row menu, Delete question (3 waits)   |
| Order and density, shared by every client           | Order and density (synced across windows)                                  | sort menu, compact list (3)           |
| Choose which parts of this setup the template keeps | Choose what to include in this template                                    | save panel, sequence pill (2)         |
| needs more choices                                  | needs a few more settings                                                  | quick-launch banner                   |
| Permission changed                                  | Permissions changed                                                        | launcher escalation banner            |
| An SSH destination this helm can reach              | Connect to a machine reachable over SSH                                    | Add host (2)                          |
| Reading container hosts…                            | Loading container hosts…                                                   | Settings, Containers                  |
| Reading container leftovers…                        | Checking for other containers…                                             | Settings, Containers                  |
| Edit this host's connection                         | Connection, appearance, and permissions                                    | host menu and the scenes after it (5) |
| Edit: change the SSH destination Farhelm            | Change this host's SSH destination                                         | host settings                         |
| Farhelm will forget this host.                      | Farhelm will remove this host from your list.                              | host removal, uninstall refusal (2)   |
| Remove: forget this host                            | Remove this host from your list. Its supervisor and sessions keep running. | host removal                          |
| Clicking a web link in a terminal                   | the element `id:settings-terminal-links`                                   | Settings, Terminal                    |

The removal help is given whole, with its final period, because the dialog's own explanation contains almost the same
words. Look every new text up in the source when the plan runs: other plans change wording too. A `--gone` wait on a
text that never appears passes at once, so a wrong one there goes unnoticed.

Check: `python3 -B scripts/test-gui-screenshot-batch.py`, then one `capture` of the batch as
`docs/gpui/screenshot-batch.md` describes, with the affected scenes captured. If the capture can't run where the plan
runs, say so in the PR. No test is added: a check of every wait against the source would fail on texts composed while
the app runs.

## PR stack

| # | Bookmark               | Findings                                                      | Size                         | Rule files edited                                           |
| - | ---------------------- | ------------------------------------------------------------- | ---------------------------- | ----------------------------------------------------------- |
| 1 | `popups-end-inside`    | fractional-scaling-refuses-links-at-edge                      | ~60                          | terminal-links, terminal INTERNALS (test citations)         |
| 2 | `hidden-button-closes` | menu-stays-open-over-scrolled-away-row                        | ~50                          | layers CONTRACT (`depends`)                                 |
| 3 | `help-spares-menus`    | sidebar-help-covers-open-menu                                 | ~90, gate ~100               | session-status-row, desktop-chrome-and-ui, layers INTERNALS |
| 4 | `tunnel-messages`      | trailing-tunnel-open-clears-…, trailing-tunnel-list-offline-… | ~55, gate ~100 for the first | terminal INTERNALS (test citation)                          |
| 5 | `feedback-hints`       | feedback-failure-claims-…, trailing-feedback-close-…          | ~40                          | desktop CONTRACT (`depends`, `wire_depends`)                |
| 6 | `permission-help`      | trailing-permission-help-omits-…                              | ~20                          | harness CONTRACT (`depends`)                                |
| 7 | `digit-row`            | trailing-shortcuts-dialog-launch-sequence-digits              | ~10                          | none                                                        |
| 8 | `scene-waits`          | trailing-screenshot-scenes-stale-5669-waits                   | ~25                          | none                                                        |

No PR builds on another. PRs 1 and 2 edit neighboring lines of `layers.rs`.

## Dependencies

None.

Shared text and code, to merge in either order:

- `menus-act-on-what-you-chose` (queued) and `host-setup-questions-hold`: a menu closes when its items change. They work
  in `session_list/menu.rs` and `hosts/menu.rs`; PR 2 changes which click outside a menu closes it. Both add tests to
  `session_list/menu_tests.rs`, as PR 3 does. `host-setup-questions-hold` may move descriptions that PR 8 waits for.
- `screen-readers-reach-controls`: whether controls and help can be reached and heard. It adds a function to
  `layers/tooltip.rs` that puts focus help away; PR 3 changes only where help is drawn.
- `terminal-links-open-whole`: which text is a link. It wraps the refusal line in `terminal/disclosure.rs`; PR 1 leaves
  that file alone.
- `link-preview-refusal-advice` (queued): rewords R-7RPY1 and the refusals, and keeps the advice to enlarge the window
  for a preview that runs past the content area. PR 1 only adds a test citation to that rule, and makes such previews
  rarer.
- `tests-launcher-and-templates`: adds entries for new pictures to `docs/gpui/screenshot-scenes.json`. PR 8 edits
  others. It also moves a rule out of `layers/INTERNALS.md`, where PR 3 edits R-3Q60E.
- `rules-reach-their-code` and `screen-readers-reach-controls` edit `depends` in `layers/CONTRACT.md`, as PR 2 does.
  `app-starts-and-explains` edits the manifest in `harness/CONTRACT.md`, as PR 6 does. Whichever lands second keeps the
  other's entries and skips one that is already there.
- `session-pane-cards-offer-help`: the words of the host rail's help, not its place.
- `tab-closes-ask-and-report` (queued): a second press on a tab's close button. It relies on the button's own press
  being spared, which PR 2 keeps for a visible button.
- `direct-agent-compact-prompt` and `direct-agent-codex` (queued): the first edits another sentence of R-X68AF, whose
  text PR 6 leaves alone. The second may add a mode to `permission/words.rs`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/menus-and-help-stay-clear`: after claiming the plan, find its directory with
`cargo xtask records path plan/menus-and-help-stay-clear`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/menus-and-help-stay-clear/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-menus-and-help-stay-clear-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-7RPY1, R-E8249, R-5V0FF, R-8CCXS, R-FAJVX, R-M5XPE, R-47Y29, R-EAST9, R-SZ05K, R-99F5K: a click on a web, file or
  loopback link still needs its whole preview inside the content area, uncovered and shown. PR 1 changes the place, not
  the check.
- R-PKRA3, R-TS3VJ, R-EFMN6: what counts as covering a link preview, and as showing it, stays.
- R-MRDFC, R-Z0P6X, R-JARBF, R-XZJZF: a pop-up stays anchored to its element, with its width, its flip and its height
  cap. That includes the drag-copy notice.
- R-RWZ0K, R-KB711, R-9B0KF, R-6Z885, R-GQ2XD, R-5MHWF: an outside press closes a popover or anchored question without
  asking its hook, and closes what it opened. PR 2 only narrows what counts as inside.
- R-SH3DN, R-0R196, R-5MDE7, R-2805S, R-0SXN6, R-3VDST: a menu stays open while its row moves or scrolls, and one right
  press on another row still moves the menu there.
- R-DK175, R-PC5WR, R-4WMYZ: where focus returns, and the order the list holds while a menu is open, stay.
- R-X9JFN: the launcher's lists, the slash-command menu and the terminal's overlays use the popovers PR 2 changes.
- R-G5V54: the pointer-through popover still closes on no outside press.
- R-N5WFK, R-TNW54, R-SNKGA, R-NPQ44, R-04M12: open pop-ups keep their space, and menus and lists keep their place.
- R-GXHZE, R-QTZK0, R-T3YQ8: keyboard-focus help and hover help share one placement, so focus help beside the sidebar
  also leaves an open menu alone.
- R-2PSBB, R-G530C, R-E70HJ, R-AVV1M, R-6P6X7: ordinary, below-first, tall and short help stay as they are.
- R-CXNA1, R-2VKQY, R-41CAN, R-73T0V, R-9Q0CN, R-T4VDT, R-7X9NK, R-8NA14, R-PFT7C, R-MGBQ4, R-WEG51, R-X6MVG, R-EEJDD,
  R-8EQFY: rail and list help, the beside place with its edge, notch and ring, and the fallback stay.
- R-7WYCK, R-7H79X, R-G2PSX, R-Q8MNT, R-DQXPF, R-SEM24, R-J21MP, R-S21X7, R-CM77P, R-1JGF5: when help and the host
  progress card appear, and what they say. PR 3 may move or hide them.
- R-G4KWT, R-14Z7Z, R-97RYH: a tunnel failure stays until dismissed or the next open or close starts.
- R-CJBKS, R-Z0J91, R-NM54E, R-6D9A7: the first tunnel needs the warning accepted, and an Allow after the session's
  views went opens nothing.
- R-PSNSB, R-SGXW9, R-C5RDQ, R-Z7T07: tunnels keep their port and can be closed while the host is away, also from the
  keyboard.
- R-MQZ1J, R-AMY06, R-ZHYZF, R-XB4S7, R-37910: every failed send is said in plain words and keeps the text; a retry may
  duplicate an issue.
- R-964CS, R-P84NV: nothing leaves before Send, which stays disabled while a send is out.
- R-5X29S, R-8B8DK, R-21G3S, R-5HNH1, R-0SDB4, R-ZV6NH, R-B0G9T: only a sent message changes the remembered contact, and
  how it is written stays.
- R-YSHDZ, R-C3KTG: the helm sends the feedback, and the app's crates never depend on the helm's crate. PR 5's entries
  for the helm are `wire_depends` only.
- R-6M9NX, R-F22Q7, R-CASHR, R-KJ5VF, R-XJFST, R-RKT1Z: the feedback dialog's fields, link and controls stay, and its
  two ways to close do the same.
- R-X68AF, R-PE5YE, R-DH80T, R-X3YRS, R-5TBDD, R-01W00, R-VVCRW, R-95RYK: the permission help's words, the same in the
  launcher and on the row, where the marks show them whole.
- R-RRFDG, R-6PJ1J: what counts as YOLO stays.
- R-93XYS, R-8SP9C, R-1W0T8, R-36F9B, R-YHJA3, R-E5T6H: what digits do in a sequence, and what the shortcut list holds.
- R-QDVED, R-5RMR8, R-KRCD6, R-CZ05J: the Help menu's items, order and place stay.
- R-0GZCQ: a failure stays visible and says what to do.
- R-4J7VJ, R-NJES0: every control keeps its hover text.
- R-48XTJ: no shared code compares harnesses; PR 6 changes texts for all of them.

### Must change

**R-2XVX8** (`CONTRACT/session-status-row.md`), PR 3. Follows from the outcome, which applies R-3Q60E. The heading
stays.

Current summary:

> - R-2XVX8: Session-row hovers sit just right of the sidebar, centred on the target with a notch and accent ring;
>   without room they fall back to above or below (details in detail).

Proposed summary:

> - R-2XVX8: Session-row hovers sit just right of the sidebar, centred on the target with a notch and accent ring;
>   without room, or where they would cover an open menu, anchored question or pop-up panel, they fall back to above or
>   below, and stay hidden only while that would cover an open one too (details in detail).

Current detail:

> Every session-row hover, including the summary card and the notification bell's, sits just right of the sidebar,
> vertically centred on its target and shifted only to fit the window. A left-edge notch points back to the target's
> centre, clamped to the box's straight edge. A thin accent ring identifies a control while its help shows; status marks
> get the notch alone, with no ring. When there is no room to the right, the hover uses ordinary above/below placement
> without a notch or ring.

Proposed detail:

> Every session-row hover, including the summary card and the notification bell's, sits just right of the sidebar,
> vertically centred on its target and shifted only to fit the window. A left-edge notch points back to the target's
> centre, clamped to the box's straight edge. A thin accent ring identifies a control while its help shows; status marks
> get the notch alone, with no ring. When there is no room to the right, or the hover would cover an open menu, anchored
> question or pop-up panel (such as the notification list) there, it uses ordinary above/below placement without a notch
> or ring. It stays hidden while that would cover an open one too.

`enforced_by` gains PR 3's test in `session_list/menu_tests.rs`.

**R-WN3S5** (`CONTRACT/desktop-chrome-and-ui.md`), PR 3. Follows from the outcome. The heading stays.

Current summary:

> - R-WN3S5: Help for group headers, attention rows, host rows and Show all links is placed at the sidebar's right edge.

Proposed summary:

> - R-WN3S5: Help for group headers, attention rows, host rows and Show all links is placed at the sidebar's right edge;
>   without room there, or where it would cover an open menu, anchored question or pop-up panel, it moves above or
>   below, and stays hidden only while that would cover an open one too.

Current detail:

> The help appears just beyond the sidebar's right edge.

Proposed detail:

> The help appears just beyond the sidebar's right edge. Without room there, or where it would cover an open menu,
> anchored question or pop-up panel, it follows R-2XVX8's fallback.

`enforced_by` gains `review`, as R-2XVX8 has: its tests check only the place beside the sidebar.

**R-3Q60E** (`crates/gui/farhelm-gui/src/layers/INTERNALS.md`), PR 3. Follows from the outcome's "Apply the check that
list help already uses": that check also tries below. The heading stays.

Current summary:

> - R-3Q60E: An open popover keeps its space; help that would cover it moves above or hides for that frame.

Proposed summary:

> - R-3Q60E: An open popover keeps its space; help that would cover it takes its fallback place or hides for that frame.

Current detail:

> An open popover keeps its space. If the preferred card would cover it, try above, and hide the card for that frame if
> the popover still needs the space. An answer inside an anchored question can use space in that question's panel.

Proposed detail:

> An open popover keeps its space. If the preferred card would cover it, help beside a surface tries its fallback
> (R-73T0V), and below-first help tries above; the card is hidden for that frame if the popover still needs the space.
> The fallback of help for a control inside a popover gives way only to the popovers above that one. Rail help that
> would cover an open popover is hidden at once (R-CXNA1). An answer inside an anchored question can use space in that
> question's panel.

`enforced_by` gains PR 3's test.

Test citations only: R-7RPY1 and R-E8249 (PR 1), R-N5WFK (PR 3), R-G4KWT (PR 4).

No rule text changes for the other findings: their rules already say what the app will do.

### Concerns

Triggers in root `INTERNALS.md`:

- R-3BX7G: no. No message between helm, supervisor and app changes.
- R-6D400: no. Terminal and agent hosts are not touched.
- R-RDJKN: no. The feedback request and its endpoint stay; only words in the dialog change.
- R-ZM4W8: no. Nothing is stored.
- R-QMPWJ: no. Sessions and conversations are not touched.
- R-C5698: no. The installer, updater and release contents stay.

Path-independent questions:

- What an older or newer component sees: no. Everything is inside the desktop app and one development file.
- What survives a restart: no. Tunnel failures stay in memory for the connection, as today.
- Installer or updater layout, the Mac bundle, the release site: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: no. The tunnel warning, its consent and
  the check before a link opens stay the same. PR 6 rewords a disclosure to what its rule already demands.
- A per-harness or per-provider branch outside the named places: no.

## Release note

No release note needed.
