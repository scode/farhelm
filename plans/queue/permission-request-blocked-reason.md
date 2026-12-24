# Goal: a permission request says why it can't be answered yet, and looks answerable only when it is

You are the executing agent. This file is self-contained: you have none of the planning conversation. It is run under
`plans/.agents/executing.md`, "Executing one plan", whose steps govern claiming, pushing, blocking, delivering and
closing. Where this file cites an instruction file, follow that file as it stands when you run.

This plan runs after `direct-agent-antigravity-questions.md`, which changes the same guard code for its question dock.

## The checkout

The goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing your working directory (the innermost one; a `.git` file counts). Your
first action is to confirm that one of its remotes points at that repository. If none does, stop before the resume
protocol, write nothing (the log included), and say that the goal has to be started from a checkout of the project. Do
not try an enclosing checkout instead. Every project path below is relative to that checkout's root.

Read the state of `main`, bookmarks and PRs when you start. Line numbers are left out on purpose; find the named
functions.

## The goal

In an Antigravity (Farhelm) session, a permission request waits in a bar above the prompt editor: the action, one button
per option, and a line of the keys that answer. While one of Farhelm's own approval dialogs is open, the request takes
no answer (R-WSGMQ). Its buttons are dimmed and its line of keys is blank, but nothing says why, the buttons' hover text
still says "Send this answer to the agent", and `y` types into the prompt. Separately, every request ignores answers for
its first 0.4 seconds, and again for 0.4 seconds whenever it can be answered again, and the bar shows nothing of that:
the buttons look ready while they do nothing.

Make the bar say what is wrong in the first case, and look unanswerable in both.

The request, verbatim from `TODO.md`, "Immediate":

> **Explain why a permission request can't be answered yet.** While a Farhelm approval dialog is open, an Antigravity
> (Farhelm) permission request takes no answer, but nothing says why, and `y` types into the prompt. Where the line of
> answer keys was, show a short text such as "Answer the approval above first", and let keys keep typing. Make the
> dimmed buttons' hover text and spoken name say the same (the hover text still says "Send this answer to the agent"),
> keeping each option's own name. Also keep the buttons dimmed and the answer keys hidden until the 0.4-second pause is
> over, whenever a request appears or can be answered again, as Farhelm's own approval dialogs already do for their
> pause. Look at the result to make sure that new requests don't feel sluggish. From plan
> `approval-cards-cover-ask-bar`.

### Acceptance criteria

1. While any of Farhelm's approval dialogs waits, the bar's line of keys reads "Answer the approval above first", on one
   line. The text is in the accessibility tree, not only drawn (R-R6TZG).
2. Meanwhile each option's button is dimmed, the hover text it shows from then on is "Answer the approval above first",
   and its spoken name is the option's own name followed by the same words. The name drawn on the button does not
   change.
3. Keys keep going to the prompt editor meanwhile: `y` types. Nothing about which keys or clicks answer changes.
4. For the 0.4 seconds after a request appears, or after it can be answered again, its buttons are dimmed and the line
   of keys is blank. When the pause ends, both appear without the user doing anything: no key, pointer movement or
   incoming data is needed.
5. The bar looks answerable exactly when the request takes an answer by key or click, from the next draw on. This goes
   by the request as a whole. Two kinds of option keep today's ordinary look and today's behavior while the request
   takes answers, although they don't answer themselves: one scrolled partly out of view, and one whose ID another
   option of the request shares.
6. Nothing moves when the look changes: the bar, its buttons and the editor keep their size and place.
7. The length of the pause, when it starts and restarts, and what an answer is checked against are unchanged.
8. The existing approval pictures (`direct-agent-approval`, `direct-agent-voice-approval` and their compact versions)
   still show an answerable request and compare equal to their references.
9. You looked at the bar just after it appeared, after its pause, and under an approval dialog, and the report says what
   you saw.

## Decisions already made

Asked for by the maintainer (the request above): the text and its place, hover text and spoken name, keys that keep
typing, dimmed buttons and hidden keys during the pause, and looking at the result.

Settled by the maintainer on the planning questions page on 2026-12-23:

- **In the background, or behind a menu or dialog that takes focus, the request is dimmed until it works.** It becomes
  answerable, and looks it, 0.4 seconds after the user is back. The maintainer chose this over an ordinary look while
  the user is away.
- **The reviewer for every PR is `opus` at high effort** ("Review gate").
- **No release note is needed.**

Binding repository constraints:

- The guard protects an approval: a key or click meant for something else must never answer (R-N40W8, R-K1HWE). This
  plan changes how the bar looks, never what it accepts.
- One-shot deadlines go through the ticker (`ticker::after`), whose handle cancels on drop (R-2HHWP). No other timer.
- The accessibility layer cannot report a button as busy, so while an approval dialog waits the name carries the reason
  (`Button::busy` docs in `crates/gui/farhelm-gui/src/components/button.rs`). The other cases keep the name, as an
  answer on its way does today.
- The explanation is status text, so it must reach assistive technology (R-R6TZG).
- Option names are agent text and stay escaped, and join the app's words only in a `HostSentence`, in the spoken name
  too (R-TVR0D, R-67S0N, R-N9C6S).

Chosen by the planner, open to a simpler equivalent:

- **One predicate decides the look.** Draw from `ask_ready`, which every key and click must already pass, instead of a
  second list of reasons. Two lists would drift, and the bar would again look ready when it is not.
- **Only an approval dialog gets words.** The pause is too short to read anything in. A window in the background or a
  menu explains itself. In those cases, and while an answer is on its way, the line is blank and the hover text and name
  stay as they are.
- **Options that share an ID keep their look.** `answer_rendered` refuses them one by one, while the request's other
  options still answer, and `ask_ready` knows nothing of them. Dimming them would need a second reason per button, which
  nobody asked for. Never move that test into `ask_ready`: it would refuse the good options too. Two waiting _requests_
  that share an ID are different. `ask_ready` refuses those (`ask_unique`), so the whole bar is dimmed.
- **No new picture in the screenshot catalog.** Tests cover the states, and new references would need a publish.

## Implementation outline

All in `crates/gui/farhelm-gui/src/`, mostly `direct_agent/view.rs`. Find the named items; earlier plans move them.

- `ask_bar` computes `busy` from "not live, answering, or an approval dialog is open". Compute it from `ask_ready`
  instead, after the bar's guard state is settled for this draw. The line of keys is hidden when `busy`, with its room
  kept as now; when `approval_card_open`, it shows the explanation instead of `ask_hint`.
- Option buttons: keep the drawn sentence and the measured width from the option alone. When an approval dialog is open,
  pass the explanation as the hover help and as the end of the accessible name. Use one constant for the words.
- End of the pause: today nothing redraws then. Where the presentation callback (`prompt::when_shown`) records
  `shown_at`, also start `ticker::after(ASK_GUARD, ...)` that notifies the view. Keep its handle in the `shown_at` cell
  itself, next to the instant: `disarm` and a new `RenderedAsk` already replace that cell, so cancelling needs no new
  field or path. `Arming`, the approval dialogs' own pause, is not reused: it starts from the store and its timer
  decides whether answers count, which this guard must not do. If the question dock's plan extracted a guard that
  `RenderedAsk` and the dock share, put the deadline there. Giving the dock a dimmed look is out of scope.
- The deadline only asks for a draw. `ask_ready` still compares the clock itself, so a late or early wake-up can never
  let an answer through.
- The bar already redraws when the state behind the predicate changes: the activation observer and `follow_store`
  notify, and a dialog or menu opening or closing redraws the window with this view in it (`ask_bar` docs). Rely on
  that.
- Pictures: `goldens/direct_agent.rs`, `advance`, stages the approval scenes, the voice one included. With this change
  all four would be captured dimmed: `shown_at` is set by a next-frame callback, and headless draws do not deliver
  those, so moving the clock alone does nothing. Stage them in this order: activate the window; after a draw with the
  window active, call `window.simulate_next_frame(cx)`, as `goldens/launcher.rs` does; then move the clock by
  `ASK_GUARD` through the scene state's `advance_clock`. That takes one more staging step than `advance` has now. Keep
  the voice scene's total advance at 3 seconds, so its drawn times do not change. Never add a render branch for scenes
  or tests (R-RQX27).

Update the documentation that describes the old look: the module docs' "Answering by key", `ask_hint`, `ask_ready`,
`RenderedAsk`, `ASK_GUARD`, `ask_bar`, and the "Why" of the test named below. Cite the two rules there instead of
restating when a request can be answered. Follow the repository's documentation rules for the rest.

In the same PR: remove the TODO entry; amend the last sentence of the unreleased fragment
`releasing/changelog.d/permission-guard-while-covered.md` to say that the request says so and that its answers stay
dimmed until they work, instead of adding a second fragment (if a release has taken that fragment, add a new one per
`AGENTS.md`, "Changelog fragments"); and update `website/docs-notes.d/approval-dialog-holds-permission-requests.md` if
it still exists.

Run the user-facing text review (`.agents/user-facing-text-review.md`) once at the end. The maintainer's request gives
the line's words, so a suggestion to change their meaning goes into the report, not into the code.

### Tests

Follow `.agents/test-authoring.md`. Tests drive the real view through the harness in `direct_agent/tests.rs`.

- `the_ask_bar_offers_no_answers_while_an_approval_card_waits` expects an empty line of keys. Change it to expect the
  explanation, the hover text and the spoken name with the option's own name first, and that `y` types. Hover after the
  dialog arrives: a tooltip already showing keeps its old words (R-KYSGE).
- The spoken name stays escaped for an option whose label holds control or bidirectional characters.
- `ambiguous_requests_and_answers_send_nothing`: with two requests under one ID the bar is dimmed; with two options
  under one ID it is not, and the third option still answers.
- A new request: dimmed and without keys at once, still so just before 400 ms, then answerable-looking at 400 ms with
  nothing but the clock moving.
- The same after the last approval dialog closes and after the window is active again. Assert in the existing
  `the_guard_starts_over_*` tests where that reads naturally, rather than writing a parallel family.
- A request replaced, or covered, during its pause: the old deadline does not end the new pause early.
- The bar and editor keep their bounds across the three looks, and the explanation stays on one line, in a 320 px pane
  too.

### Out of scope

The guard's rules and length, the approval dialogs themselves, the question dock's look, other sessions' surfaces, and
any setting for the pause.

### Scope reassessment

The expected size is a few dozen lines of product code plus tests, rules and comments. A second statement of when a
request can be answered, a new timer or animation, any change to what the guard accepts, or a change outside the direct
agent surface and its pictures would be a substantial departure. Before implementing one, run a fresh-context review at
your own model and effort. Give it the request, the decisions, this outline, the current diff and the proposed departure
(what changed, why it is necessary, which simpler alternative was ruled out), a private findings file, and this charter:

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

Repeated corrective reviews of the same component also call for this before another round of repairs. A close
reuse-versus-duplication call within the agreed scope is yours to make after the review; log it as a DECISION.
Sub-agents you give work to stay inside this outline: an unapproved mechanism is left unimplemented and reported back.

## Resume protocol

After the checkout check, and once you hold the plan's claim, invoke the `agent-resumeable` skill with the plan's
working log: `log.md` in the directory that `cargo xtask records path plan/permission-request-blocked-reason` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read all of it, compare it with
the open PRs and the repository, and continue from where the work stands. If it does not, this is a fresh start. Nothing
is logged beside the checkout.

## Execution mode

No-workhorse mode, the default for plans. Send no unit of your own decomposition to a weaker model or a lower effort
than your own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active when you start, stop it for this goal. Sub-agents at your own model and effort are allowed when they would finish
the work sooner at the same quality, though this change is probably too small for that to pay. If concurrent agents
could conflict, give them separate jj workspaces and merge the results yourself. You own the stack and the PRs.

The review gate and the scope reassessment are not units of your decomposition. Neither are the sub-agents that
`plans/AGENTS.md`, "Sub-agents this file requires", lists (the resume check, the cold reads, the spec-compliance review,
and the user-facing text review at the model that file fixes): they are exempt from this section. Launch a sub-agent
natively when the harness has the model, and through `scode-harness-shellout` otherwise.

## PR discipline

Use the `jjstack` skill. One PR is expected, with the bookmark `plan/permission-request-blocked-reason/01-say-why`: the
look, the words and the rule texts all touch the same few lines. If you find a reason to split, keep a linear stack,
with each spec edit in the PR whose code makes the old text false and each fragment edit in the PR whose change it
describes. Bookmarks are `plan/permission-request-blocked-reason/<nn>-<short-name>`.

The base is `main@origin`, or this plan's own open PRs on a resume; never another plan's PRs. Set it up as
`plans/.agents/executing.md`, "Executing one plan", step 6 says, and stay on it: no rebase onto a newer `main` during
the run or before delivery. PRs stay drafts. Never mark one ready and never merge. When a PR needs correcting, including
one from an earlier run of this plan, restructure it instead of adding a correction on top. Never edit `plans/`.

Commit and PR text follow `AGENTS.md`, "Conventional Commits". Do not edit pages under `website/src/content/docs/` or
anything under `scripts/docs-shots/`. The only docs edit is the existing note in `website/docs-notes.d/` named in the
outline.

## Review gate

Before any PR is finished, have its changes reviewed by one fresh-context agent on **opus at high effort**. The
maintainer chose this reviewer, so it is an explicit demand for the model and effort. Its prompt names the repository
root, the commit range or bookmark, a findings file in your scratch directory, and carries this charter in full, since
the reviewer has no other context:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Include this file's acceptance criteria in the prompt. For test changes, also give it the full text of
`.agents/test-authoring.md`. Address what it finds before moving on. The spec-compliance review comes after this gate,
not before it.

## Validation

Choose checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md`,
"Finishing work" plus the entries that apply. This is a desktop app change with spec, Markdown and test edits, so expect
the affected `farhelm-gui` tests run through `python3 scripts/record-test-run.py`, the approval pictures through
`scripts/check-gui-goldens.py --scene 'direct-agent-*'`, which should show no difference, clippy and formatting, the
test-sleep check, `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, and
`python3 -B scripts/todo-picker.py check`. Do not run the whole battery. The live-install fence in `AGENTS.md` applies
throughout.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's own watchdog, the
Deno script `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. Do not write another one.

- **Status file:** `farhelm-plan-permission-request-blocked-reason-watchdog.json` in the parent directory of the
  executing checkout, derived as that skill's "Placing the files" describes. It never goes in the record's directory.
- **Watched paths,** each passed as `--path`: the checkout root, the home directory, the system temp directory, the
  status file's directory, your scratch directory, and any worktree or build directory you later create on another
  filesystem (restart the sampler to add one). The interval is 60 seconds, with the script's default alert levels.
- **Claude Code:** run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. When either expires or
  restarts, stop the other, arm both again with the observer first, then run `check`. An expiry is routine; a monitor
  exit is a monitoring failure.
- **Codex:** arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and carry on. After each callback, acknowledge it and arm a
  fresh observer. After a `STALE`, also stop the hung sampler through its handle, act on any alert in its output, and
  arm a new one. A `codex exec` session uses the fallback.
- **Acting on it:** on `ALERT`, `WORSE`, or a `check` that reports a shortage, stop launching work, remove worktrees and
  build caches this run owns, wait for or stop the job most likely responsible, and resume once `check` passes. If
  nothing you own frees enough, log it as a blocker and keep launches paused. On `STALE`, `ERROR`, a monitor exit or a
  failing `check`, pause launches, stop a hung sampler before starting another so that two never write the same file,
  and resume once `check` passes. A sampler that dies again before writing a sample, or a source still unreadable after
  a restart, is logged as a blocker and retried at the next natural boundary. `RECOVERED` and `FRESH` need only a
  `check`. Run `watchdog check --status <file>` before every new workload and at natural boundaries.
- **Verification,** once per session before the real monitors, on throwaway status files in your scratch directory with
  `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its
  status file is reported as an exit; a sampler with `--stall-after 2`, watched by an observer armed first, gives
  `STALE` within two intervals of the missed sample. Stop the throwaway runs.
- **Fallback:** if neither mechanism exists or verification fails, log that, run the sampler as a plain background
  process, and rely on `check`. Do not poll the status file on a timer. Without `deno`, launches pause until it is
  installed.
- **Lifecycle:** log the monitor handles, status path, watched paths and mechanism, and include them in handoff notes.
  If the status file's heartbeat is still fresh at the start of a session, stop the earlier session's monitors through
  their logged handles, or else the `pid` in the file, before starting yours. Ignore callbacks from runs this session
  did not start. A resumed session runs `check` before its first launch. Stop your monitors when the plan closes.

## Decisions and the unattended fallback

Log major design decisions in the working log as you make them, labelled DECISION, with the alternatives, above all ones
that could reasonably have gone the other way.

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no optional question,
no offer of more work, no closing "should I also". Every fork is either yours to decide and log, or a block. Decide
routine implementation forks inside the agreed scope, and drop planner-invented machinery that the acceptance criteria
turn out not to need. Block, per `plans/.agents/executing.md`, "Executing one plan" (Blocking), when the remaining work
needs a material widening of scope, a weakened guarantee, a dropped acceptance criterion, or a rule change that needs
the maintainer and is not listed below. Finish independent authorized work first. A review finding or a log entry is not
authorization. Things worth knowing and possible follow-ups go into the report as statements.

If the question dock's plan has already changed something this file asks for, keep the test, drop the duplicate change,
log it and say so in the report. That is not a block. If a picture cannot be kept unchanged, that is a finding to
resolve in the scene's staging, not a reason to publish a new reference.

## Done criterion

Every PR of the plan exists as an open draft and has passed its review gate, and the latest `## Decisions` entry in this
file, if there is one, is satisfied. Writing and delivering the report is your closing step under
`plans/.agents/executing.md`, not part of the goal. Merging is not yours.

## Spec compliance

Reviewed at planning per `.agents/spec-compliance-review.md`. The execution-time review is the one
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 require. `.agents/spec-compliance-review.md`,
"Repeating a review", decides whether anything is reviewed again. Verified local text and spec corrections do not
restart the code review, scope reassessment or unaffected runtime checks. A rule change not listed here that needs the
maintainer is a block.

### Must honor

- R-N40W8, R-K1HWE: the guard's length, start, restarts, target checks, fresh presses and visible-option rule stay as
  they are, and options that share an ID stay unanswerable while the others answer.
- R-WSGMQ: an open approval dialog holds the request back wherever it is drawn; a late-answer notice alone does not.
- R-Y35VV, R-6VHWT: an answer key that dictation consumes answers nothing.
- R-2HHWP, R-S3PJN: the end of the pause is a `ticker::after` deadline whose dropped handle cancels it.
- R-TS3VJ: the guard and its deadline start when a frame is shown, not drawn.
- R-6A4K7: the redraw is requested from the deadline's callback, never during prepaint.
- R-ARD2Y: whether the window is active comes from the ticker.
- R-TVR0D, R-67S0N, R-N9C6S, R-V21EK: option names stay escaped and isolated, and join the app's words only in a
  `HostSentence`, in the spoken name too.
- R-4J7VJ, R-RKT1Z: every button keeps hover text, below first.
- R-KYSGE: a tooltip already showing does not change; the new help applies when help next shows.
- R-R6TZG: the explanation reaches assistive technology.
- R-7Q1B1: dimmed buttons stay focusable and still scroll their list.
- R-F20D9: the request, its options and the editor keep their room at every supported size, and clock ticks leave the
  highlight and the guard alone.
- R-ZXHK1: the line's color is a theme token, and the approval pictures stay as they are.
- R-RQX27: no drawing branch exists only for tests or pictures.

### Must change

What the guard accepts does not change in either rule.

- **Confirmed by the maintainer, word for word, on 2026-12-23:** both R-N40W8 texts below, summary and detail.
- **Confirmed in substance on 2026-12-23:** that R-K1HWE changes to match. The page did not show its wording, which
  follows from R-N40W8's and from how the code decides.

**R-N40W8** (`CONTRACT/direct-agents.md`).

Detail, current text (the end of the paragraph that starts "Keys and clicks apply only to the displayed request"):

> An unchanged uncovered redraw in an active window leaves the guard alone.

New text, as a paragraph after it:

> While the request takes neither keys nor clicks, the 400 ms guard included, its buttons are dimmed and the line naming
> the answer keys is blank, its room kept. This goes by the request as a whole: an option scrolled partly out of view,
> or one whose ID another option shares, keeps its ordinary look while the request takes answers. While an agent
> approval card waits, the line says to answer the approval above first instead of being blank. Each button's hover text
> says the same, and so does its spoken name, after the option's own name. The keys go to the editor meanwhile.

Summary, current text:

> (`Alt+1/2/3` with a draft; guard reset, visibility and empty-editor rules in detail).

New text:

> (`Alt+1/2/3` with a draft; guard reset, visibility and empty-editor rules in detail). The bar is dimmed and names no
> keys while it takes no answer, and says why while an approval card holds it back (detail).

**R-K1HWE** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`).

Detail, current text:

> A card can wait for long with the bar in plain sight and the editor focused, so meanwhile the answer buttons are drawn
> busy and the bar's line of keys is hidden, its room kept. The keys then go to the editor.

New text:

> The answer buttons are drawn busy and the line of keys is hidden, its room kept, whenever `ask_ready` refuses. What
> refuses only one option or one key changes neither: a clipped option, an option ID that another option shares, a
> composing input method. The look follows at the next draw, so every handler still checks for itself. A card can wait
> for long with the bar in plain sight and the editor focused, so meanwhile the line says why, as do the buttons' help
> and names. The keys then go to the editor. A ticker deadline (R-2HHWP) that starts with the guard and is cancelled
> with it asks for the draw that ends the pause; it decides nothing about an answer.

Summary, current text:

> A key scrolls to a hidden answer without taking it.

New text:

> A key scrolls to a hidden answer without taking it. Draw the buttons busy and hide the line of keys while `ask_ready`
> refuses; an approval card puts its reason there (detail).

The question dock's plan edits both rules first. Apply these changes to the text you find, and keep its words about the
dock.

**`enforced_by`** of both rules: the new and changed tests. `the_ask_bar_offers_no_answers_while_an_approval_card_waits`
is listed under R-K1HWE only; add it to R-N40W8.

**History**: a dated entry in `spec-lore/HISTORY.md` citing R-N40W8, with the request, that the maintainer chose a
request dimmed until it works over an ordinary look while the user is away, and that what the guard accepts did not
change. A dated entry in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` citing R-K1HWE: the look is
drawn from the check itself, so that a dead bar does not look ready, and only an approval dialog gets words. No rule is
retired and no rule ID is added.

### Planning checklist of concerns

- R-3BX7G, R-6D400 (wire protocols): no. Only the app's drawing changes.
- R-RDJKN, R-C5698 (release site, installer, updater): no.
- R-ZM4W8 (persisted state): no. The guard and its deadline live in the view's memory.
- R-QMPWJ (running sessions), restart survival, older or newer components: no.
- The CLI agents are taught, or what they see: no.
- New outbound connection, credential, trust decision or destructive action: no. An approval guard is nearby, but what
  it accepts is unchanged; only its look is.
- Per-harness branch: no. The bar is shared by every directly integrated agent.

## Release note

No release note needed.
