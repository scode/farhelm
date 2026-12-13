### What this was about

In an Antigravity (ACP) session, the desktop app treats a prompt as started only when the agent's echo of the prompt is
directly followed by the start of its turn. The protocol promises that order (R-6A50T). The supervisor sent each viewer
the agent's events one at a time, and between any two events it could also send that viewer a warning about its own
refused input, such as a `/clear` typed right after a prompt. When such a warning landed between a prompt and its turn
start, the app concluded the turn had not started. It then dropped an early Ctrl+C or Escape. If the prompt had been
sent while the agent was still starting, the app kept showing it as waiting and blocked sending until the user
reconnected. Nobody reported this from use; a trailing code review found it.

At triage the maintainer chose `fix code`: deliver each runtime step's events to a viewer as one unit, keep the wire
format and the protocol as they are, and leave the desktop app unchanged.

The supervisor now hands a viewer every runtime step's events as one batch. The viewer's sender writes the whole batch
before it looks at refusal warnings again, so a warning can only land between steps. On the wire nothing changes: every
event is still its own frame, with the same pause and stall handling per frame, and there is no protocol bump. The fix
covers all three shapes the order matters for: a prompt and its turn start; a startup prompt, its turn start and the
agent becoming ready; and a turn's end in the same step as the next prompt.

### Things you should know

- **The viewer backlog now counts batches, not events.** A viewer that falls 4,096 publishes behind is disconnected and
  attaches again from a fresh snapshot, as before. A batch can hold several events, so a viewer that is still reading,
  but slowly, can lag by more events than before before that happens. A viewer that stopped reading is still
  disconnected after the same number of publishes. The rules on how far a viewer may fall behind before it is
  disconnected name no unit, so they still hold. The disconnect message now says "updates" instead of "events" for the
  same reason.
- **A batch can hold more than one step, but never part of one.** When viewer input runs a step and the session then
  publishes, every step since the last publish goes out together. Only splitting a step would break the order the
  desktop relies on.
- **The supervisor's service now declares three product areas it already served.** The spec review at planning found
  that the supervisor's protocol server already implements session creation, agent CLI environments and terminal tabs
  (its code cites their rules) without declaring them in its module manifest. The PR declares them, so spec reviews of
  those areas now include that code. No behavior changes.
- **The automatic spec-review routing was widened (not in the plan).** The spec review found that a code-only change to
  the supervisor code that produces the direct-agent stream never brought two sets of rules into review: the desktop
  app's rules built on this order (among them R-DBDAA, the early Escape/Ctrl+C rule, and its rules for prompt and turn
  state), and the helm's rules for relaying the stream. The module map's automatic routing for supervisor-wire changes
  now also fires on the supervisor's stream runtime and viewer sender, and brings in the desktop app's direct-agent
  CONTRACT and INTERNALS and the helm's sessions CONTRACT. The cost: every change to the protocol files that already set
  off this routing, even ones unrelated to the direct-agent stream, now has about 18 KB more to read in its spec review.
- **R-3BX7G was left unchanged.** R-3BX7G is the root INTERNALS rule that lists what to read when answering the
  supervisor-wire question by hand. For a while the PR also widened its list to match the new routing. A procedure
  change that landed on main during the work made any change to a root INTERNALS rule's meaning need your approval, so
  that edit was reverted. The rule now lists fewer contracts than the automatic routing reads. That is harmless when the
  routing fires, but someone answering the question by hand for a change it does not fire on (an agent driver change,
  say) reads only the shorter list.
- **Changelog:** the plan said no release note was needed, but the changelog rules require coverage for every `fix`, and
  the plan's acceptance criteria asked for it. Since Antigravity (ACP) has not been released yet, its unreleased
  changelog fragment got a paragraph describing this fix instead of a new fragment.

### Open questions and possible follow-ups

- Should R-3BX7G's read list be widened to match the automatic routing, adding the helm's sessions CONTRACT and the
  desktop app's direct-agent CONTRACT and INTERNALS for a change to the direct-agent stream? It needs your approval as a
  root INTERNALS rule change. Recommendation: yes, so a person answering the question by hand reads the same contracts
  as the automatic routing.
- Possible follow-up: `scripts/spec-for` routes a module's wire dependents only when that module's CONTRACT changes,
  never on a code-only change. A tool change could replace the per-path trigger fix made here.
- Possible follow-up: R-6A50T's `enforced_by` could name the ordering test and the single-batch test that now pin it.
  The proto CONTRACT was left untouched here to keep the change narrow.

### The PRs

- #5363 (`plan/acp-viewer-step-order/01-batch-viewer-steps`): batch each runtime step's events for viewers, write a
  batch whole before any refusal warning, add tests; declare session creation, agent CLI environments and terminal tabs
  in the supervisor service manifest; widen the automatic spec-review routing for supervisor-wire changes; queue,
  triage, TODO and changelog bookkeeping.

### Checks run, reused and skipped

- Run: recorded nextest run `3080aa30-08c6-4227-88b1-89948c79019e`,
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/direct_stream::/) | test(/direct_agent::/)'`, 133 passed. It
  includes all three new tests. The ordering test runs every step shape 64 times, with a refusal arriving while the
  sender is held mid-batch by backpressure and with one arriving together with a batch. The single-batch test checks
  that a prompt sent to an idle session reaches a viewer as a single batch with its turn start right after it. The third
  checks that shutdown still interrupts a sender held mid-batch.
- Run, deliberately failing (to show the tests catch the bug): `887d3cc5-7f70-403b-a93b-6b1f7fe29be8`, the sender
  changed to let refusals in mid-batch, fails the ordering test; `7f21d809-d2f9-4b12-af01-e8dd74c83213`, the runtime
  changed to publish one event per batch, fails the single-batch test. Both changes were reverted.
- Run: `cargo fmt --check`; `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`; the test-sleep checker;
  `scripts/spec-for check` (0 errors); `scripts/check-agents-md.py`; `releasing/check-changelog.py format`;
  `dprint check` on the changed Markdown.
- Reused after the rebase: since the work was based, main gained only plan files, triage bookkeeping (the outcome
  ledger, its archive and the review queue index) and the spec-review procedure, and no code, so run `3080aa30` still
  covers the code that would land. Changes made after that run were a test docstring, spec routing text and changelog
  wording.
- Skipped: the full test battery, desktop goldens and end-to-end tests. Only the supervisor's direct-agent stream
  changed, the desktop app did not, and the wire is byte-for-byte the same.

### Review gate

- Opus 5.5 at high effort, general review: nothing blocking. It found that no runtime-level test pinned one batch per
  step (now added), two doc comments that said "one batch per step", an unstated backlog trade-off, a vacuous test
  assertion, a test phase that rarely raced, and per-trial setup cost. All were fixed.
- Spec-compliance review, sharded in two, four rounds:
  - Round 1: one routing gap.
  - Round 2: the fix was incomplete (the desktop INTERNALS and the helm's sessions contract were still not routed, and
    the rule text overclaimed).
  - Round 3: clean.
  - Round 4, run under the review procedure that changed on main and after the rebase and the R-3BX7G revert: clean on
    both shards.

  Every rule the plan listed as must-honor complies. The plan's one listed spec edit, the service manifest's
  `implements` entries, was made, and each new entry is backed by code the module owns. Record-only notes are the
  R-3BX7G mismatch and the R-6A50T `enforced_by` idea above.

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was built on main, main had gained only the delivery of this
plan's own report. The stack already sat on the landing of agent-launch-and-mode, which changed the same part of the
supervisor: the limits on how much one step of an Antigravity (ACP) session may add to a saved session. Those limits
count only messages on their way to the agent, and this plan changes only how events reach viewers, so the two do not
interact, apart from the refusal warning under "Possible follow-ups". The PR rebased without conflicts and changes
neither the protocol version nor a database.

#### Fixes made at landing

Two test comments in #5363 pointed at the review finding "in the review queue", which the same PR moves to the triage
outcomes archive. They now name `TRIAGE_OUTCOMES_ARCHIVE.md`. No change to code or rules.

#### Review

The cross-plan review found no interaction with anything on main. Two spec-compliance reviewers split the rules between
them. Both found everything compliant, and nothing needed you:

- The change makes the code keep what the protocol rule on a prompt and its turn start (R-6A50T) already promised: no
  event between them. Before it, a warning about the viewer's own refused input could land there.
- The rules on how far a viewer may fall behind name no unit, so they still hold now that the limit counts batches.
- Each of the three product areas the supervisor's protocol server now declares is backed by code that server owns.
- The widened automatic routing for supervisor-wire changes is a change to which rules a review reads, not to any rule,
  so it needed no approval.

#### Possible follow-ups

- The report's open question stands: whether to widen R-3BX7G, the root rule listing what to read for a supervisor-wire
  change by hand, to match the automatic routing. Both reviewers agree it is not wrong as it stands and that widening it
  needs your approval.
- The protocol rule on a prompt and its turn start (R-6A50T) could name the two new tests that now pin it as what
  enforces it, as the report suggests.
- `scripts/spec-for` still brings in a module's wire dependents only when that module's CONTRACT changes. A code-only
  change to the Antigravity driver therefore still does not route the desktop app's and the helm's rules; the routing
  fix here covers only the two supervisor files this plan changed.
- Round 439's landing notes (agent-launch-and-mode) asked whoever fixed the TODO entry about keeping a prompt's echo and
  the start of its turn together to test it while the agent's output is held back. Holding output back makes the
  supervisor refuse a viewer's input with "the agent is not reading its input" more often, and that refusal could land
  between a prompt and its turn start. It is a refusal of the viewer's own input, like the others this plan holds until
  a step is written, so the fix covers it. No test brings it about by holding the agent's output back, though: the new
  tests stop the sender mid-batch directly. A test that holds the agent's output back and checks the order is an
  optional follow-up.

#### Checks

The plan was checked at its rebased tip (`9042cf32`), before the landing's comment fix. The merged head differs from it
only in two test comments and in queue bookkeeping under `plans/`, none of which any test reads.

Run on the test worker, an arm64 (aarch64) Ubuntu machine:

- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`: no warnings but the unused notification-settings
  method main already has, which is why they ran without `-D warnings`;
- `cargo build -p farhelm --locked`: built;
- through the recorder, the supervisor's and the helm's whole test packages plus the end-to-end tests of directly
  integrated agent sessions (`cargo nextest run --workspace --exclude farhelm-desktop` with the filter
  `package(farhelm-supervisor) | package(farhelm-helm) | (package(farhelm) & test(/direct_agent/))`): run
  1ce6b03b-1c61-4e49-a6a7-c114b90cf708, 4,018 reported as passed. They include the plan's three new tests and 22
  end-to-end tests that drive directly integrated agent sessions through a real supervisor. One of them printed a
  runtime `SKIPPED` and returned early, which is missing coverage, not a pass: a login-shell check that needs zsh, which
  the worker lacks. It covers nothing this plan changed. The executor had run only the supervisor's direct-agent unit
  tests, so this is the first run of the rest of the supervisor and of the helm, which relays the stream, against the
  change;
- the supervisor's doctests, through the recorder (`cargo test --locked --doc -p farhelm-supervisor`): run
  0a69a3e3-5523-402a-b334-5fd3ccdcdce6, exit 0. The crate has no doctests, so this run tested nothing.

Run locally at the same tip: `python3 -B scripts/spec-for check`: 0 errors, before and after the fix;
`cargo fmt --all -- --check`, also after the fix; `python3 releasing/check-changelog.py format`; the test-sleep check
(`python -B scripts/check-test-sleeps.py`); `python3 scripts/check-agents-md.py`: 0 errors and only the warnings main
already has. `dprint check` passed on every changed Markdown, JSON and TOML file except `TRIAGE_OUTCOMES_ARCHIVE.md`,
which is already unformatted on main. The plan only appends to it, and its appended entries are formatted.

Reused: the executor's deliberately failing runs (887d3cc5-7f70-403b-a93b-6b1f7fe29be8 and
7f21d809-d2f9-4b12-af01-e8dd74c83213), which show the new tests fail when the sender lets a warning in mid-batch or the
supervisor sends one event per batch. The landing changed neither the tests nor the code they check.

Skipped:

- the rest of the workspace's tests: only the supervisor's direct-agent runtime and viewer stream changed, and the
  messages on the wire are byte for byte the same, so the desktop app and the other crates see nothing new;
- the screenshot goldens, the desktop app's end-to-end smoke and its lifecycle run, since the desktop app did not
  change;
- the real-agent tests, which spend vendor turns and are opt-in;
- hosted CI, which runs only on demand.
