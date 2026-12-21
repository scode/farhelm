# Show how to cancel dictation

## Start and resume

First confirm the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace
enclosing the working directory (a .git file counts). A remote must name the GitHub repository scode/farhelm, allowing
SSH and HTTPS and optional .git suffix. Never try an enclosing checkout. On mismatch stop before writing anything,
including a log, and report that this goal needs a Farhelm checkout. All project paths are relative to that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", resolve the working log as log.md in the
directory printed by `cargo xtask records path plan/voice-cancel-hint`. Invoke agent-resumeable with its resolved
absolute path immediately after the checkout check when running this goal. An absent log means a fresh start. Otherwise
read it all, reconcile with jj, GitHub and the latest Decisions, and resume per steps 5–7. Follow
`plans/.agents/outside-files.md`, "When records are pushed". Start the watchdog below immediately after the resume
protocol, before delegating.

## Request and decisions

> When you hold down the voice dictation button, nothing in the UI tells you how to cancel. Make it obvious that you can
> keep holding the button and press any other key to cancel. Work out the UI details during planning.

The maintainer wanted “textual instructions that are concise and obvious” and one-handed cancellation with a nearby key.
Reaching for Escape defeats the point. Assume someone choosing a modifier for this dedicates that side to dictation and
accepts losing ordinary editing combinations during a recording.

- Use the mockup's **Keep holding and press any other key to cancel.** Center it as secondary text inside the existing
  bar below the microphone row. Aim for one line. Wrap when space requires it. Include it in the accessible status. It
  takes no focus.
- Show it immediately in both Opening and Listening in the terminal and direct agent, only while a single held modifier
  can still cancel the recording it started. Include custom sides and the interval before a tap becomes hands-free. Hide
  it on release. Exclude hands-free recording and pending stop, multi-key and function-key triggers, notes, errors,
  paused retry and sending.
- The maintainer chose “Stop keys Farhelm handles” and explicitly approved the exceptions below. The press that cancels
  and its repeats must do nothing else in Farhelm. With the default trigger, Right Option+1 cancels without answering.
  Left Option+1 still works under ordinary guards. macOS or an input method may already have acted. Leave mouse gestures
  and hands-free typing alone.
- The maintainer left implementation choices to the executor for simplicity and reliability. Keep existing timing,
  recording, delivery and preferences.

## Implementation outline

One PR. The hint and the behavior it advertises have to agree. Paths here are under `crates/gui/farhelm-gui/src/` unless
otherwise stated.

1. Carry the initiating gesture from actions.rs into voice/controller.rs status. Reuse the existing transitions. Reading
   preferences again could misidentify a recording after a settings change. Use the same eligibility test for showing
   the hint and taking the key. A remembered start can outlive a failed opening. A paused retry or a recording resumed
   hands-free must survive stale input.
2. Extend the existing modifier cancellation in actions.rs. Keep press accounting and armed capture first. Stop the key
   only on actual cancellation of the live hold, before physical shortcuts, bindings and listeners. Keep
   voice_interaction for fresh cancellation using focus at press, waiting status and existing throttling. The pane
   listener will miss that press. Preserve higher Escape priorities and drag and sweep cleanup. In focus.rs preserve the
   inclusive 500 ms Escape guard across modifier release, including modified Escape, without widening other closing
   guards.
3. Reuse voice key identity, repeat matching, key-up and blur/reset handling. A consumed key's release must never stop
   another recording. Retain its repeat suppression across trigger release and re-press until that key comes up. Leave
   fresh presses alone. A second modifier can cancel without swallowing a later unrelated key. No new capture mode,
   timer, OS interception, vendor edits or per-shortcut workarounds.
4. Use the shared voice/overlay.rs and existing composer_room calculation in direct_agent/view.rs. Budget extra height
   only for the hint. Keep the terminal grid fixed. Check normal and compact permission layouts at supported text sizes,
   including 320 px panes, with long device names. Keep readiness, level, elapsed time, mic choice, permission options
   and draft usable.
5. Extend fake-recorder and GPUI coverage in voice/tests.rs, session_pane/tests.rs, direct_agent/tests.rs and
   focus_tests.rs as applicable. Adapt voice_option_chords_keep_their_ordinary_target and its enforcement links,
   retaining ordinary hands-free cases. Cover both phases and surfaces, accessible text, tap transition and exclusions,
   failed, stale, displaced and timed-out starts, retry, both release orders, repeats, re-press, side matching, fresh
   input, mouse and IME. Check attention when waiting starts after trigger down, Escape after release, Shift+Enter and
   traversal, Ctrl+C, Command shortcuts including physical digits, and terminal input. After the 400 ms guard with a
   draft, prove cancellation neither answers nor reveals a clipped option. Verify ordinary behavior separately with the
   other side.
6. Make all spec edits below in this PR. Inspect the voice scenes in both themes with real text, adapting
   goldens/session_pane.rs and refreshing affected references as needed. Run targeted tests and relevant checks per
   `AGENTS.md`, "Tests and validation". Follow `AGENTS.md`, "Changelog fragments", for the unreleased voice entry.
   Remove the quoted TODO and assignment. Leave website docs and screenshot specs alone. Flag the bound-side exception
   for the next keyboard shortcuts and session docs refresh.

## Execution and review

Use jjstack. Keep a linear stack of small coherent draft PRs on main@origin or this plan's own open PRs per step 6. Use
bookmarks of the form `plan/voice-cancel-hint/<nn>-<short-name>`. Restructure corrections into their owning PR,
including resumed work. Stay on the step 6 base. Follow step 9 before every push. Never mark ready, merge or edit plans/
by hand. Follow `AGENTS.md`, "Conventional Commits".

No-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. Block on a pre-existing
active galaxy-brain conflict before dependent work. Never assign implementation to a weaker model or lower effort.
Consider same-model, same-effort agents when useful, with separate workspaces for concurrent writers and integration by
you. Use native agents where available and scode-harness-shellout for unavailable models. The required reviews are
exempt, including the resume check, Blocked and report cold reads, spec reviewers and final user-facing text reviewer in
`plans/AGENTS.md`, "Sub-agents this file requires".

Before finishing each PR, require **one fresh-context Opus 5.5 agent at high effort**. Supply the runtime checkout root,
range or bookmark, acceptance criteria, a private findings filename and the full text of `.agents/test-authoring.md` for
tests. Give it this charter.

> Review the PR for correctness, bugs, unhandled cases, broken invariants and deviations from the acceptance criteria.
> Assess design fit with the goal and codebase, simpler alternatives and idiomatic use of each language. Write findings
> to the named file, most severe first. Give the file, quoted code, problem and smallest fix. Edit nothing else and
> touch no VCS state.

Resolve findings before proceeding. Run the final holistic wording review under step 11. The goal is achieved when every
required PR exists, is open and gated, together meets the acceptance criteria and satisfies the latest Decisions. Then
deliver and close under steps 11–12.

## Scope reassessment

Before a substantial departure, duplication, unplanned generalization or another repair round after repeated corrections
to one component, use a fresh-context reviewer at your own model and effort. Reuse a suitable independent checkpoint.
Supply the request, decisions, outline, constraints, relevant paths, diff, proposed departure, why needed, simpler
alternative ruled out and private findings path. Give this charter.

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

Keep delegates within the outline. Have them report new dependencies, checks and incomplete work at handoff and leave
unapproved mechanisms unbuilt. Log major choices as DECISION with alternatives. Decide routine forks including close
reuse choices after reassessment, dropping unnecessary machinery. Never ask questions or make offers in conversation.
Put optional ideas and caveats in the report. Scope expansion, weaker guarantees or omitted requirements need an agreed
fallback or a decision. Continue independent work, then block per step 10 on any required unresolved decision. Neither a
log nor a review authorizes a change. Remove superseded obligations, code and checks when scope shrinks.

## Resource watchdog

Resolve the scode-build-goal skill's scripts/watchdog with realpath. Run it with Deno throughout execution. Keep
farhelm-plan-voice-cancel-hint-watchdog.json in the parent directory of the executing checkout, outside the plan record.
Pass each watched directory to sample with --path, including the checkout root, home, system temporary directory, status
directory, session scratch and any new workspace or build directory on another filesystem (restart with it added).
Sample every 60 seconds. Use defaults. Disk alerts below 5 GiB free (a quarter for volumes under 20 GiB) or below both
10% and 20 GiB. Available memory including cgroup limits alerts below both 10% and 4 GiB. Expect an alert, another per
quarter lost and recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

## Spec compliance

The planning review covered both path shards and all five product parts. Follow `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`, "Repeating a review". A single complete final review
commissioned for both scopes can cover this one PR. Verified local text and spec corrections do not restart ordinary
review, scope reassessment or unaffected runtime checks. Block on any unlisted change requiring maintainer approval.

### Must honor

- R-STXSN, R-SMCM7, R-F64VS, R-4DGJ9 preserve prior decisions except the confirmed changes. Record the confirmation and
  reconcile summary and detail.
- R-QDBET, R-5HAG9, R-48XTJ keep the shared Rust GPUI path.
- R-765KA, R-KJ5VF, R-569FE, R-0GZCQ, R-T9XA9 keep dispatch consistent, prevent accidental actions, surface errors and
  preserve release history.
- R-AM5N4, R-PPJJJ, R-2P4J5, R-MC1DX, R-D30DP, R-27FD6, R-22S1P, R-AM9XZ keep deadlines, readiness, late callback
  invalidation, retry, draining, delivery, activity release and shutdown warnings.
- R-PFA82, R-H800G, R-ZX8CM, R-TQJ0F, R-WJQ5D preserve preference ownership, resets and escaped device names.
- R-R6TZG, R-1AA63, R-QTNR6, R-W4PPP, R-A373P, R-3WZ1J, R-F20D9, R-7Q1B1 keep status accessible and controls usable at
  720×560 and in 320 px panes with warnings, uploads, chips and menus.
- R-VZAZZ, R-4J7VJ, R-8SP9C, R-1W0T8 keep Mac-only modifier handling, shortcut display and control help.
- R-K1HWE, R-9K1CK, R-51AQN, R-DBDAA, R-QHC43 preserve explicit permission presentation, guards, interrupt behavior and
  slash menu priority.
- R-Q52B9, R-XJGTX, R-CZFGC retain shared sizing, editor shortcut exclusions and inert surfaces.
- R-REG31, R-B6QNX, R-RPNXY, R-TJPYT, R-6V6DF preserve closing guards and fresh-press rights.
- R-8E0C9, R-X3YRT, R-9ZHBH, R-17VXP, R-QDSMJ, R-N4AK9 keep one interceptor and gesture-local suppression with native
  identities.
- R-J71VR, R-8GH0R, R-QA2VK, R-7H6BW, R-VWZ6A, R-BKMZE, R-XQ00Q, R-R94TA retain focus, pointer and held-key accounting
  and physical rows.
- R-ZTWH0, R-08A13, R-52JBW, R-TWPXK, R-AMSNJ, R-834EB preserve capture priority and cancellation, IME bypass, printable
  input and terminal chord rules.
- R-7PYY6, R-AE8SZ, R-14JB5 preserve Escape cleanup.
- R-0Y33Y, R-11XY6, R-8XZ82, R-46MDH count fresh waiting-pane interactions at press with existing per-session
  throttling.
- R-3G09N, R-TP5EW, R-JARBF, R-K76XK retain overlay placement, capped menus and grid geometry.
- R-ZXHK1, R-S3PJN, R-7KSHE, R-NJES0, R-43P5B use shared theme, roles and clock.
- R-VE9DD, R-T7BJX, R-9CBSD, R-HSMRA, R-RQX27 use real layout, activated windows, frame flushes and injected doubles.
- R-G77EW, R-E29QB, R-7V91N, R-K1MAG keep dictation on main surfaces and leave the terminal to the program.
- R-QHKAV, R-PTGV1, R-69Y1W, R-3X53C, R-1G35Z, R-WQ1JJ, R-B0PDJ, R-Y5AV7 preserve delivered keys, encoding, sizing and
  terminal host input.
- R-KGT1P, R-T9ZRX, R-R870F, R-DKAHM, R-C1C20, R-453WA, R-XEHXG, R-M0DN7 keep ordinary tab shortcuts and guards.
- R-Q0EMW, R-NJ651, R-QAPWR, R-2F5EB, R-9H90D keep template dispatch for remaining keys.
- R-KAMR0, R-G6GBH, R-76E2N, R-9066H preserve existing attention, status and downstream input semantics.

### Must change

Make these edits with the behavior. Keep all surrounding clauses. Record the maintainer's explicit confirmation of the
following exceptions in `spec-lore/HISTORY.md`, including configured Command, Control and Shift, the default Option side
and permission answers.

#### Hold or tap · R-6VHWT

Current summary excerpt

> A chord or terminal grid press cancels the lone modifier gesture and passes through.

Approved replacement

> A chord or terminal grid press cancels the lone modifier gesture. Consume the key that cancels an active hold and its
> repeats in Farhelm. This takes precedence over ordinary Farhelm shortcuts and editing, after armed capture and
> Escape’s existing priorities (R-2P4J5). Mouse presses pass through. See detail for system and input method limits.

Current detail

> If another key or a mouse press on the terminal grid joins a lone modifier before release, immediately discard any
> recording started by that press and leave the combination (e.g. Right Option with Backspace or Option-drag to select
> text) to its usual recipient.

Approved replacement

> If another key or a press on the terminal grid joins a lone modifier before release, immediately discard any recording
> started by that press. When that key cancels an active hold, consume the cancelling press and its repeats in Farhelm,
> even if the modifier comes up first. This takes precedence over ordinary Farhelm shortcuts and editing, after armed
> capture and Escape’s existing priorities (R-2P4J5). Do not run a shortcut, send terminal input, edit a draft or answer
> a permission request with that press. Fresh presses follow the usual rules, including the Escape guard (R-REG31).
> Leave mouse input alone. This applies to keys Farhelm handles. It cannot prevent actions macOS or an input method
> already took.

#### Keyboard focus · R-Y35VV

Current summary exception

> except the configured voice shortcut and plain Escape during active dictation.

Approved replacement

> except the configured voice shortcut, the key that cancels a held recording and its repeats (R-6VHWT), and plain
> Escape during active dictation.

Keep “The terminal and the direct-agent editor give the configured voice shortcut to dictation (R-6VHWT).” and add

> Dictation also takes the key that cancels a lone-modifier recording and its repeats before any app shortcut,
> permission answer, terminal or editor action (R-6VHWT).

#### Permission shortcuts · R-N40W8

Current summary and detail excerpts

> A pending permission request pins above the editor showing the exact untruncated action and options; keys and clicks
> act only on the shown request and option on the current connection after a 400 ms guard, requiring fresh keypresses
> (`Alt+1/2/3` with a draft; guard reset and empty-editor rules in detail).

> Alt plus a digit can still answer with either in the draft.

Keep those rules and add to both

> An answer key consumed by dictation (R-6VHWT) neither answers nor selects an option.

#### Terminal keys · R-869QJ and R-174A5

Current

> Shift+Enter (the exact chord, no other modifier, outside IME composition) is sent as one ESC CR input in every
> terminal tab; in a directly integrated agent's prompt editor it starts a new line.

> Cmd/Ctrl with = or − and no Shift reach a focused terminal unless configured for dictation (R-Y35VV). There is no
> interface zoom.

Approved

> Unless consumed by dictation (R-6VHWT), Shift+Enter (the exact chord, no other modifier, outside IME composition)
> sends one ESC CR input in every terminal tab and starts a new line in a directly integrated agent's prompt editor.

> Cmd/Ctrl with = or − and no Shift reach a focused terminal unless taken by dictation (R-Y35VV). There is no interface
> zoom.

#### App shortcuts and editor keys

Keep ordinary shortcuts and add this qualification to the desktop and direct-agent summaries

> These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

Apply that sentence to the affected summary bullets and align their details. Current excerpts in
`CONTRACT/direct-agents.md` and `CONTRACT/desktop-chrome-and-ui.md` are R-ATSYP “one action per fresh press” (including
Ctrl+C), R-W8J6F “Cmd+Q still close the app”, R-VM3S6 “Cmd+N in the Mac desktop app opens New”, R-X3S14 “invokes the
open session's header Delete”, R-JV4T2 “opens Rename”, R-SSWX3 “work from terminal focus”, R-RSZ8T “a focused terminal
sends them to its program”, R-WTM2M “opens the quick switcher” and R-NV6YA “opens Keyboard shortcuts”. Scope other
ordinary shortcut promises through the dispatch exception.

#### Consequences of the settled behavior

Apply each to the summary and matching detail where relevant.

- In `CONTRACT/voice-dictation.md` R-EF4P7 retain “Expose both states to assistive technology.” Add “While a lone
  modifier is held to record, show and expose to assistive technology that pressing another key cancels the recording.
  Show this hint only during that hold.”
- In `CONTRACT/terminal-core.md` R-869QJ qualify “It applies in every terminal tab” with “unless consumed by dictation
  (R-6VHWT)”. In R-174A5 change “unless the user chooses one as the voice shortcut” to “unless dictation takes the key”.
- In the GUI voice CONTRACT R-QSGV2 change “leaves the chord to its usual recipient” to “leaves the chord to its usual
  recipient unless R-6VHWT consumes the cancelling key and its repeats”.
- In the focus CONTRACT R-R3P45 change “The configured voice shortcut and plain Escape” to “The configured voice
  shortcut, the cancelling key and its repeats (R-6VHWT), and plain Escape”. In R-54985 replace “Active dictation leaves
  the slot free so ordinary typing still works.” with “Active dictation leaves the slot free and takes only its own keys
  (R-Y35VV).” Pin R-EF4P7 in implements_rules for gesture classification.
- In focus INTERNALS R-DYCFS replace “The interceptor matches physical-key rows before any binding or listener and stops
  the key.” with “For keys left by focus guards, capture and dictation, the interceptor matches physical-key rows before
  any binding or listener and stops the key.” In R-WDPFA detail change “the interceptor needs none” to “the focus guards
  need none” for key-up.
- In the layers CONTRACT R-X7RG1 extend “otherwise a focused terminal keeps Escape” with “unless dictation consumes the
  key under R-6VHWT”. Pin R-6VHWT in implements_rules.
- In the direct_agent CONTRACT R-P8XKC change “Shift+Enter breaks the line” to “Shift+Enter breaks the line unless
  dictation takes it (R-6VHWT)”.

### Concern checks

- R-3BX7G and R-6D400. No wire, version, persisted format, fixture, replay, checkpoint or terminal host change. Only
  visual references may change.
- R-RDJKN and R-ZM4W8. No web, setting, default or restart change. Gesture state is local and transient.
- R-QMPWJ and R-C5698. No older-session dependency, installer, updater, bundle or release site change.
- Terminal input changes. Reviewed `CONTRACT/terminal-core.md`, `CONTRACT/keyboard-focus.md` and
  `CONTRACT/voice-dictation.md`. The program no longer sees the cancelling press or repeats. No CLI change.
- Permission dispatch changes under `CONTRACT/direct-agents.md`. The approved exception prevents an answer. No new
  authority, trust decision, credential flow, outbound connection or destructive action. No per-harness or provider
  branch.

## Release note

No release note needed.
