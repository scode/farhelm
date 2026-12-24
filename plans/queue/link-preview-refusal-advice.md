# Advise enlarging the window only when a link's preview doesn't fit

## Goal

Pointing at some web links shows a preview of where the link goes, and a click counts only once the user has had the
whole preview on screen. A refused click explains itself. Today that explanation tells the user to enlarge the window in
several cases where the window's size has nothing to do with it. Keep that advice for a preview the window is too small
to show, and give every other "you hadn't seen it yet" case wording that says to hover again.

The original request, from TODO.md:

> **Adjust the refusal message when a link click arrives before its preview was shown whole.** Clicking a link whose
> destination preview was covered by an approval card or clicked a frame too early currently shows
> `"Can't open link: the full link preview isn't visible. Enlarge the window and hover again."` Enlarging the window
> does not help when an overlay covered the preview or the click was simply too early; hovering again is enough. Give
> the covered or too-early case wording that does not tell the user to enlarge the window, while keeping the
> enlarge-window advice when the window really is too small to fit the preview. From plan
> `tunnel-hint-covered-presentation-wait`.

### The wording

| Why the click is refused                                                                                                               | Explanation                                                                                                          |
| -------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| The preview doesn't fit the window: it runs past the content area, or it was held back because it could only be drawn over the pointer | Unchanged: `Can't open link: the full link preview isn't visible. Enlarge the window and hover again.`               |
| Something covers the preview at the press                                                                                              | Unchanged: `Can't open link: the link preview is covered by another panel. Move the pointer and hover again.`        |
| The preview fits and is uncovered, but had not been on screen like that yet, or no current preview was open at the press               | New: `Can't open link: the link preview wasn't fully shown when you clicked. Move the pointer away and hover again.` |

### Acceptance criteria

These hold in terminals and in a directly integrated agent's transcript, for hyperlinks a program writes and for remote
loopback addresses on a Mac, with a plain click and a Cmd-click.

- A click on a preview that is drawn but not yet shown gets the new wording. So does one whose cover has just gone,
  before a frame showing it whole has been on screen.
- A click with no current preview, unless that link is held back for its size, gets the new wording: none was drawn yet,
  it was put away (by Escape, or by an earlier press), or it was drawn before the tunnel hint it needs.
- A click on a link whose preview is too large for the window gets the enlarge advice, on the first click and on a
  repeat click without moving the pointer.
- After a click refused as covered or too early, a repeat click without moving the pointer does not advise enlarging the
  window. The link is held back at that point, so no preview is open.
- A preview that is covered at the press keeps its own wording.
- Which clicks are accepted or refused does not change, nor do the checks on the destination that come before this one.
- File links do not change: the same words, and the same silence for a click that came too early.

## Decisions already made

- The new wording is the text in the table. The maintainer chose it on 2026-12-23 over a shorter one. "Move the pointer
  away" is there because a refused link stays held back until the pointer moves: to another cell in a terminal, and off
  the link in a transcript.
- The covered case keeps its wording. It already gives the right advice. What the request describes as covered is a
  cover that has just gone, and a repeat click on a refused link.
- A file link clicked too early stays silent. That is R-M5XPE, a rule the maintainer confirmed.

## Implementation outline and requirement sources

The refusal reason already exists: `Hidden` in `crates/gui/farhelm-gui/src/terminal/disclosure.rs`, turned into words by
`Hidden::link_words` and used by both surfaces through `Destination::admit` in `terminal/tunnels.rs`. Extend it. Add no
second notion of visibility.

1. `Hidden::Unpresented` gets the new words in `link_words`. That covers the drawn-but-not-shown cases.
2. `Hidden::NotVisible` today also means "no current preview". Separate that from "doesn't fit", with a new variant
   whose `link_words` are the new words. These return it:
   - `disclosure::visibility`, for a missing record and for one from an earlier frame (`pointer_covers` returning
     `None`);
   - `click_visibility` in `terminal/attached.rs` and `direct_agent/links.rs`, when no matching panel is open, except as
     step 3 says;
   - the `unwrap_or` defaults in the terminal's `press` and the transcript's `pressed`.

   For file links the new variant shares `NotVisible`'s arms in `Hidden::file_words` and `FileLinks::clicked`
   (`terminal/files.rs`). Reusing `Unpresented` would silence file refusals that explain themselves now.
3. A click on a link held back because its preview is too large finds no open preview either, and must still say to
   enlarge the window. Give each surface one memory of that, beside its hold (`refusal_waits_for_hover` in the terminal,
   `refused` in the transcript), and write it everywhere the hold is set:
   - The preview was drawn over its own pointer (`AttachedTerminal::display_covers_pointer`, `TranscriptLinks::left`):
     too large, but only if that preview is still open. Neither function checks that. A preview put away with Escape
     leaves its last bounds behind, so the hold can also begin when the pointer moves along the same link to where the
     preview was and a dialog or card then covers it. That wrong hold is a known bug, queued as
     `review_feedback_queue/trailing-transcript-links-left-stale-dismissed-bounds.md`. Leave it there, but record such a
     hold as not too large, so its click gets the new words.
   - A click was refused: too large exactly when the press's saved visibility is `NotVisible`. That is a preview that
     ran past the content area, or a repeat click on one already held back for its size.

   `click_visibility` reads it where it finds no matching open preview: a link held back as too large gives
   `NotVisible`, anything else the new variant. It is read only while the hold lasts, so it needs no cleanup of its own.

   Tie the memory to the link it was for, as `HeldBackFile` and the transcript's `Held` do (there, a flag beside
   `refused` is enough). In a terminal, output can put another link under the resting pointer while the hold lasts, and
   a click on that one gets the new words. Do not change when a web link's hold ends (R-5V0FF, R-8CCXS): the check in
   `render` that ends a hold when output replaces the link stays for files only. For the same reason leave
   `held_back_file` alone on both surfaces. It decides when a file's hold ends and whether a file click may be refused,
   so recording web links or refused clicks in it would change which clicks are accepted or explained.
4. Correct the doc comments that describe the old mapping: on `Hidden`, `link_words` ("the old app's `admitDisclosure`
   wording"), `file_press_counts`, the held-back state, `display_covers_pointer`, and in `direct_agent/links.rs` on
   `Disclosure`, on `TranscriptLinks::left` and in the module docs ("A refusal holds the link back"). Give the new
   variant its local meaning and a citation of R-7RPY1, not a copy of the rule.
5. Edit R-7RPY1 and R-8CCXS to the texts under "Must change" below, in the same PR.

Tests, in the existing harnesses:

- `terminal/attached/tests.rs`: `assert_early_press_refused` and
  `a_tunnel_offer_needs_its_hint_in_the_painted_osc_panel` expect the new words.
  `a_window_too_small_for_the_whole_destination_refuses_the_click` (held back over its pointer) and
  `a_click_whose_destination_is_not_fully_visible_is_refused` (past the content area) expect the enlarge advice, and
  each gains a repeat click. Add a repeat click after a covered refusal, a click after Escape put the preview away, and
  the replaced link: an oversized hyperlink is held back, output replaces it with a short one under the still pointer,
  and a click gets the new words and opens nothing.
- `direct_agent/tests.rs`: its own `assert_early_press_refused` expects the new words.
  `a_refused_loopback_address_stays_held_back_under_a_still_pointer` already clicks twice on a preview past the content
  area, and keeps the enlarge advice both times. `a_tunnel_at_the_printed_byte_limit_needs_the_whole_encoded_display`
  keeps it in its clipped cases and gains a repeat click. Check every other use of `NOT_VISIBLE` for which case it
  stages. Add a repeat click after a covered refusal, and a click after Escape. Add the hold in step 3 that is not about
  size: after Escape the pointer moves along the link to where the preview was, a card covers it and goes, and a click
  gets the new words.
- The file link tests pass unchanged. That is the evidence that file links did not move.
- Spell out the new sentence literally in at least one test per surface, not only through `link_words`.

No screenshot golden shows the changed text at planning time: the staged refusal is the covered one.

Where the requirements come from:

- The request: which cases stop advising a larger window, and which keep it.
- The maintainer's answer on 2026-12-23: the new wording.
- Repository rules: those under "Spec compliance", and `.agents/test-authoring.md` for the tests.
- Planner choices: the "no current preview" cases and the repeat click count as "hover again is enough", found by
  reading the code. Without them the wrong advice would come back on the second click.

## The PR

One PR, `plan/link-preview-refusal-advice/01-refusal-advice`, type `fix`. It holds the code, tests, the spec edits
below, the changelog fragment, and the removal of this plan's entry from TODO.md ("Adjust the refusal message when a
link click arrives before its preview was shown whole", in "Plan follow-ups").
`releasing/changelog.d/link-preview-shown.md` describes the wait that produces most of these refusals. If that file is
still there, decide by `AGENTS.md`, "Changelog fragments", whether this belongs in it. The wrong advice also shipped
before it, on a click with no preview open.

## Starting and resuming

1. Checkout check, before anything else. This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The
   checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts
   as well as a `.git` directory), never an enclosing one tried after the nearest one fails. Confirm that one of its
   remotes points at that repository. If none does, stop, write nothing (the log included), and report that the goal has
   to be started from a checkout of the project. Every project path in this file is relative to that checkout's root.
2. Resume protocol. Run `cargo xtask records path plan/link-preview-refusal-advice` from the checkout root. The `log.md`
   in the directory it prints is this plan's working log. Invoke the `agent-resumeable` skill with that file's absolute
   path. If the log exists, read it and carry on from where it stops, checking it against the open
   `plan/link-preview-refusal-advice/*` PRs and the repository, never starting over. If it does not exist, this is a
   fresh start.
3. Follow `plans/.agents/executing.md`, "Executing one plan", for the claim, the base, pushes, records, blocking,
   delivery and closing. This file says what to build. That file says how a plan runs.
4. Start the resource watchdog ("Resource watchdog" below) before the first delegation or build.

## Execution mode

No-workhorse mode. Do not send any unit of your own decomposition to a weaker model or a lower effort than your own, and
do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
active, stop it: this file is the instruction to. Sub-agents at your own model and effort are fine when they are likely
to finish sooner without costing quality, though this plan is small enough that none may be worth it. Concurrent agents
that could conflict run in separate worktrees or jj workspaces whose results you merge back. You own the stack and every
PR. A sub-agent whose model you cannot launch natively, the reviewers included, goes through `scode-harness-shellout`.

The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists are exempt from the ban above: the resume
check, the cold reads of a Blocked question and of the report, the spec-compliance review, and the user-facing text
review. The review gate keeps the model and effort named under "Review gate", and the scope reassessment runs at your
own model and effort.

## Scope reassessment

Before a substantial departure from the outline (a new mechanism, a mechanism that does the job of an existing one, a
generalization the outline does not plan, or a change to when a click is accepted, a launch is allowed or a template is
saved), run a fresh-context review of the departure at your own model and effort. Give it the original request, the
decisions, the outline, the current diff, and the departure: what changed, why it is necessary, and which simpler
alternative you ruled out. Repeated corrective reviews of the same code also call for one before another repair round.
Its charter, in full:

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

A close reuse-versus-duplication call that stays within the agreed scope is yours to decide after that review. Log it as
a DECISION. Keep sub-agents inside the outline: one that finds it needs an unapproved mechanism leaves that part undone
and reports it.

## PR discipline

- Use the `jjstack` skill. The base is `main@origin`, or this plan's own open PRs on a resume, never another plan's PRs.
  Do not rebase onto `main@origin` during the run or before delivery (`plans/.agents/executing.md`, "Executing one
  plan", steps 6, 8 and 11).
- Bookmarks are `plan/link-preview-refusal-advice/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never
  merge one.
- A PR that needs correcting is restructured, not corrected by another PR on top. That holds for every open PR of this
  plan, including ones an earlier run built.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Changelog fragments follow `AGENTS.md`,
  "Changelog fragments". Choose and report validation by `AGENTS.md`, "Tests and validation", and the files it names.
- Never edit `plans/`, the docs pages under `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing the PR, have its changes reviewed by one fresh-context agent on `opus` at `high` effort. That model and
effort are a demand, not a suggestion. Launch it natively or through `scode-harness-shellout`. It has no other context,
so the prompt gives the checkout root, the commit range, this file's path, the file to write findings to, the full text
of `.agents/test-authoring.md`, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Apply the supplied test-authoring rules to
> changed tests. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address what it finds before moving on. The spec-compliance review and the user-facing text review are separate and come
after it, as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, order them.

## Resource watchdog

Mandatory for the whole run. Use the Deno script `scripts/watchdog` that ships next to the `scode-build-goal` skill's
`SKILL.md`, resolved to its real path with symlinks followed. Do not write your own. Its module docs describe each
subcommand.

- Status file: `farhelm-plan-link-preview-refusal-advice-watchdog.json` in the parent directory of the executing
  checkout, never inside the plan's record.
- Watched paths, each passed to `sample` as `--path`: the checkout root, the home directory, `/tmp`, the status file's
  directory, your own scratch directory, and any worktree or build directory you later create on another filesystem
  (restart the sampler with it added). Interval 60 seconds, the script's default alert levels.
- In Claude Code, run ``watchdog observe --status <file>`` under one Monitor and `watchdog sample --status <file> --path
  <dir>...` under a second, both at the 30-minute maximum. Arm the observer first, then the sampler, then run `check`.
  When either expires or is restarted, stop the other and arm both again in that order. An expiry is routine. An exit is
  a monitoring failure.
- In Codex, arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and keep working. On each callback, acknowledge it and arm
  a fresh observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's
  `stdout.log`, and arm a new one. A `codex exec` session gets no wake-ups and uses the fallback.
- On `ALERT`, `WORSE` or a failing `check`: stop launching work, remove worktrees and build caches this run owns, wait
  for or stop the work most likely responsible, and resume only once `check` passes. If nothing you own frees enough,
  log a blocker and keep launches paused. On `STALE`, `ERROR` or a monitor exit: pause launches, stop a hung sampler
  before starting another so two never write one status file, and resume once `check` passes. A sampler that dies again
  before its first sample is a logged blocker, retried at the next natural boundary. Run
  `watchdog check --status <file>` before every new workload and at natural boundaries.
- In each session, prove it first with throwaway status files in your scratch directory and `--interval 5`: a sampler
  with `--synthetic-alert` delivers an `ALERT`, a sampler killed through the `pid` in its status file is reported as an
  exit, and one with `--stall-after 2`, watched by an observer armed first, produces `STALE` within two intervals. Then
  stop the throwaway runs.
- If the harness has neither mechanism or it fails that proof, say so in the log, run the sampler as a plain background
  process, and rely on `check`. Do not poll on a timer or lengthen the interval. Without `deno` there is no watchdog:
  launches pause until it is installed.
- Log the monitor handles, the paths and the mechanism. A resumed session stops an earlier session's monitors through
  the logged handles, or through the status file's `pid` when its heartbeat is still fresh, starts its own, and runs
  `check` before its first launch. Stop your monitors when the plan closes.

## Decisions while running unattended

Log each design decision that could reasonably have gone another way in the working log, labelled DECISION, with the
alternatives.

Nobody reads this session's conversation. Never ask the maintainer anything there: no question tool, no approval or plan
prompt, no offer of more work, no turn that ends waiting for an answer. Every fork goes one of two ways. If the request,
the decisions here, the specs and the code settle it well enough, decide it, log it and carry on. If it would weaken a
guarantee, drop required behavior, materially widen the scope, or change a rule that needs the maintainer and is not
listed under "Spec compliance", it is a block (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish and
push what does not depend on the answer first. A review finding or a logged decision never authorizes such a change.
Things worth knowing and possible follow-ups go into the report as statements.

## Done

The plan is done when its PR exists as a draft and has passed the review gate, the acceptance criteria hold, the TODO
entry is gone, and the latest `## Decisions` entry in this file, if any, is satisfied. Delivering the report is the
closing step, not part of the goal.

## Spec compliance

Routed at planning with:

- `scripts/spec-for crates/gui/farhelm-gui/src/terminal/disclosure.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal/tunnels.rs crates/gui/farhelm-gui/src/terminal/files.rs crates/gui/farhelm-gui/src/direct_agent/links.rs`
- `scripts/spec-for --part terminal-links`, `--part file-links`, `--part open-url-and-tunnels`

### Must honor

- R-E8249 and R-5MHWF: when a click is blocked, and the order in which clipping, a cover and presentation are judged.
- R-5V0FF: an oversized preview is held back until the pointer reaches another cell, and a click on its link is refused.
  A web link's hold does not end sooner.
- R-2VP7A: a printed address that needs no hover opens without one.
- R-47Y29, R-SZ05K, R-99F5K, R-Z6HX9 and R-NFHM0: both surfaces refuse a remote loopback click with the same
  explanation, after the destination checks.
- R-M5XPE and R-FAJVX: a file click before the preview is presented stays silent, and one on a clipped or covered
  preview explains how to move the pointer or enlarge the window.
- R-NY7J3: a copy refused for a clipped or covered preview says it cannot copy, so the new variant needs that wording
  too.
- R-HS80C and R-PZMVY: a file over the download limit stays silent, and what admits a file click does not change.
- R-PKRA3: what counts as a cover.
- R-TS3VJ: shown, not drawn.
- R-FV5SS and R-2B4KQ: where the explanation is drawn, and that it stays off the preview.
- R-R6TZG: the explanation reaches assistive technology.
- R-0GZCQ: the explanation is actionable.
- R-KJ5VF: the same case gets the same words on both surfaces.

### Must change

None of these changes was confirmed with the maintainer, because none needs it. Both follow directly from the settled
behavior.

- R-7RPY1 (`CONTRACT/terminal-links.md`), summary and detail. This follows directly from the request. Which clicks count
  does not change, so no safeguard does.
  - Current summary: "The hover discloses the target only once presented on screen, fully visible and uncovered
    (re-arming if clipped or covered); a click (or a Cmd-click tunnel open) without that is refused with an
    explanation."
  - New summary: "The hover discloses the target only once presented on screen, fully visible and uncovered (re-arming
    if clipped or covered); a click (or a Cmd-click tunnel open) without that is refused with an explanation, which
    advises enlarging the window only when the hover did not fit inside it or could only be shown over the link
    (R-5V0FF)."
  - Current detail: nothing on what the explanation advises.
  - New detail, a paragraph after "All of it is judged at the press.": "The explanation advises enlarging the window
    only when the hover did not fit inside it or could only be shown over the link itself (R-5V0FF), a repeat click
    while the link is held back for that included. Otherwise, a click on a hover that was covered, had yet to be
    presented or was not open gets an explanation that says to move the pointer and hover again."
  - Add the new tests to the rule's `enforced_by` with full repository paths, at least one of them from
    `direct_agent/tests.rs`.
  - R-E8249 in `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` stays as it is. It already points at R-7RPY1.
- R-8CCXS (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), summary and detail. The replaced link in step 3 makes its
  wording too broad. No guarantee weakens, so it does not need the maintainer.
  - Current summary: "A panel clamped over its pointer hides until the pointer changes cells; a click there gets "not
    visible", except on a file over the download limit, which stays silent."
  - New summary: "A panel clamped over its pointer hides until the pointer changes cells; a click on its link there gets
    "not visible", except on a file over the download limit, which stays silent."
  - Current detail: "so a click there finds no display and gets the "not visible" refusal."
  - New detail, in its place: "so a click on that link finds no display and gets the "not visible" refusal, which
    advises enlarging the window (R-7RPY1). If output puts another web link under the resting pointer meanwhile, that
    advice does not carry over to it."
  - Add the replaced-link test to the rule's `enforced_by`.

### Concerns

The supervisor wire, terminal and agent hosts, the release site, persisted state, running sessions, and the installer
and updater (R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698): no to each. Only the app's choice of explanation
changes. No public interface, manifest entry or shared contract changes.

The CLI agents are taught and what an agent sees in its terminal: no, the app draws these words and never sends them to
the program. An outbound connection, credential flow, trust decision or destructive action: no, the same clicks are
accepted. A per-harness or per-provider branch: no.

The execution-time review runs as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say, and
`.agents/spec-compliance-review.md`, "Repeating a review", decides any repeat. A rule change that is not listed here and
needs the maintainer is a block.

## Release note

No release note needed.
