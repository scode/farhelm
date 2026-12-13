### What this was about

Five trailing-review findings about prompts typed into a directly integrated agent's editor (Antigravity (ACP) today)
while the agent starts or works. Those prompts wait in the desktop app and go out in order once the agent can take them.
Each finding was a way that waiting queue lost a prompt, sent it somewhere it shouldn't go, or acted on it in a way the
user didn't mean. You decided each one at triage, every time with the condition that execution block and come back to
you if the work turned out much more complex than expected. None did.

- **A stale Escape cancelled the turn.** With the editor empty, Escape takes back the last queued prompt, and with no
  queue it cancels the turn. When the shown prompt was sent just before the screen caught up, the press meant to take it
  back cancelled the running turn instead. Your decision: if the prompt you saw has already gone, ignore that press, and
  keep a deliberate interrupt available.
- **A Restart could send the queue to a different conversation.** If you used "Restart with" (restart the session with
  other settings) on an agent that had not finished starting, the prompts waiting in the app stayed queued, and the
  replacement agent received them once it was ready, possibly in another conversation with other permissions. Nothing
  the app received said which run of the agent it was talking to. Your decision: keep waiting prompts tied to the run
  they were typed for, warn on replacement, and keep ordinary reconnects working.
- **Switching sessions dropped the queue.** Selecting another session while an agent was starting threw away every
  prompt waiting for it, attached file references included. Your decision: keep the queue with the session and deliver
  it in order once ready, even while another session is selected.
- **A refused setting change hid the unsent-prompt note.** After a reconnect, a prompt the agent may never have received
  is named in a note when the editor already holds another draft, and that note can be the only trace of it. Trying an
  unavailable model or effort replaced the note with the refusal. Your decision: show the two separately so the note
  stays.
- **A held Escape or Ctrl+C acted on every key repeat.** Holding Escape took back every queued prompt and then cancelled
  the turn; holding Ctrl+C cleared the draft and then interrupted. Your decision: require a fresh press for each removal
  or interruption, and keep ordinary copying and typing unchanged.

What landed, in the same order:

- Escape now acts on the queue as last drawn on screen: it takes back the newest prompt only if that prompt is still the
  newest, cancels the turn only when the screen showed no queue and none is waiting, and otherwise does nothing.
  Pressing again once the screen has caught up does what you then see. A deliberate interrupt stays available, as
  before: Ctrl+C in an empty editor interrupts the turn whatever is queued (and leaves the queue alone), and Escape
  cancels once no queued prompt is shown.
- Every snapshot the supervisor sends of a direct agent now names its run (an opaque id the supervisor already had: the
  same across reconnects and supervisor restarts, new on each Restart). The app ties its queue to the first run it saw.
  When a snapshot comes from another run, or cannot name its run, the app discards the queued prompts and shows a note
  quoting the first of them ("The agent restarted, so this wasn't sent to the new run: ..."), so it can be retyped. The
  editor's draft and its attached files stay. The other discarded prompts are not quoted. This bumps the wire protocol
  to 105.
- A session whose agent still has queued or unsettled prompts stays connected when you switch away. The app keeps it out
  of sight ("parked"), its queue still goes out in order when the agent is ready, and switching back shows the same
  view. It is let go once nothing is waiting, or when the session is gone, retired, or shows the recovery card.
- Refusals in the editor now get their own row beside the editor, under the unsent-prompt note, instead of replacing it.
  A setting change (`/model`, `/effort`) leaves every such note in place whether it goes through or not.
- Escape and Ctrl+C in the editor take one action per press. Copying a selection, closing the slash menu, and typing
  keep their repeats.

### Things you should know

- **The wire protocol is now 105.** Antigravity (ACP) has not shipped yet, so the bump costs nothing for released
  builds, but the helm, supervisor and desktop must all be on this version to talk.
- **A run the app cannot identify counts as a replacement.** If the first snapshot after connecting names no run, any
  later reconnect discards the queue with the restart note. That should not happen in practice: a 105 supervisor always
  names the run for an agent it serves, and an older one cannot connect at all.
- **The run is checked once, by the app, when it connects; the supervisor does not check it again per prompt.** The app
  checks the run once, when its viewer connection to the agent opens, and relies on that connection never outliving the
  run: the supervisor closes it when it reconnects to the agent's process after losing it, or when a Restart replaces
  the run. If that ever stopped being true, a prompt queued for one run could reach its replacement. The supervisor's
  and the protocol's contracts now both state the guarantee.
- **A parked session keeps everything it was doing.** Its shell tabs stay connected, downloads and copies it started
  keep going, and its spinner and turn clock keep running out of sight. When its host comes back after an outage, a
  parked session waits out the normal reconnect delay; only the open session reconnects at once. One small oddity: if
  you asked for a new terminal tab in that session just before switching away, the tab can open while you are elsewhere
  and be the current tab when you return. I left these as they are and plan no follow-up.
- **Queued prompts the app sends on its own count as your attention.** This follows the attention rules as written, and
  was already the case for an open session in a background window. What changes is that a parked session's queue now
  goes out while you look at another session, so such a send can clear that session's "blocked" mark and withdraw a
  blocked alert raised after you typed the prompt. It cannot hide a waiting permission question, because the queue holds
  while one is pending. Whether this is what you want is the open question below.
- **A session whose note names a discarded prompt stays parked until you return to it**, so you see the note. That costs
  at most one extra connection per such session.
- **Prompts discarded at the recovery card get no note.** When a parked session shows the recovery card, its queue is
  discarded silently, the same as for the open session today. That card already tells you the run ended; I did not
  propose a follow-up, but naming the discarded prompts there would be the fix if you want one.
- **The "put back in the editor" note stays after you replace the editor's text**, now also when you run a setting
  command. That was already true for ordinary edits.
- **Escape can still take back a queued prompt scrolled out of view.** The stale-press check compares against what was
  drawn, not against what is visible in a scrolled transcript. This was true before.
- **The held-key check can misread one rare case.** The editor learns whether a key is held from the last key press,
  until a click. An action that arrives with no key behind it (an Edit menu item, say) after a held key was let go reads
  as held. Nothing reaches the editor that way today: on a Mac the editor's Ctrl+C never takes that path, and Linux has
  no menu bar. If something ever does, the result is a skipped interrupt, the safe side.
- **One product rule was added beyond the plan.** The direct-agents product rule on the local prompt queue (R-ATSYP) now
  says holding `Esc` or Ctrl+C takes back, clears or cancels at most once per press. The plan listed only the desktop
  module's rule. The spec review asked for the product promise because the docs page and changelog make it. Under the
  narrower rule on which spec changes need your approval, which landed on main during this work (only security-critical,
  cross-cutting or low-confidence product changes do), it is a feature-level edit that directly records your triage
  decision, so it did not need your sign-off. Its history entry credits the behavior to your decision and the wording to
  the executor.
- **Wording you approved was merged into one sentence.** At planning you approved, word for word, R-ATSYP's sentence
  that Escape "can still interrupt a turn before it appears" with no local queue shown or pending. The rule also kept
  its older promise that Escape then cancels the running turn. The final spec review merged the two into "Escape cancels
  the running turn, and can interrupt a turn even before it appears", with no change of meaning, and the history entry
  says so.
- **The keyboard rule on once-per-press shortcuts gained a clarification.** That rule (R-17VXP, keyboard focus) keeps
  one list of shortcuts that ignore key repeat. It now says the list is for actions that ignore repeat everywhere, and
  that a key ignoring repeat for one owner and only in some states (this editor's Escape and Ctrl+C) is checked in that
  owner's code. Putting the shared text-field Escape or Copy on the list would have dropped repeats in every text field.
- **Changelog:** Antigravity (ACP) is unreleased, so each PR added a paragraph to its existing fragment rather than a
  new entry, as the plan said.

### Open questions and possible follow-ups

- **Should a queued prompt the app sends on its own count as your attention?** Today it does (the rules R-8XZ82 and
  R-X79PX count any prompt the app sends for you). The case against: another rule says earlier attention does not count
  (R-Q43TG), and R-X79PX itself declines to count other frames the app sends by itself, while a queued prompt was typed
  earlier, possibly before the alert it now clears. Keeping it as is means a blocked alert can vanish without you having
  seen it. Counting only the moment you typed the prompt fixes that, at the cost of a rule change and the plumbing to
  carry the typing time. Recommendation: count the typing time; it is a rule change for you to decide.
- **A refused prompt can block a queue, and main now refuses more often.** A change that landed on main during this work
  (recovering busy ACP sessions) refuses prompts with "the agent is not reading its input" whenever an agent is
  producing output faster than the app reads it and its output is being held back. The app has an accepted gap there: a
  refused send keeps showing as "sending…" and the queue waits behind it until a reconnect. With this plan, a parked
  session in that state also stays parked, so it keeps its connection and its queue never goes out until you return and
  reconnect. This plan didn't cause the gap. Possible follow-up: treat a refused send as unsent, with the usual note, so
  the queue can move on.
- **The queued plan `acp-supervisor-prompt-queue` calls the snapshot's run field `run_id`.** This work named it `run`.
  That plan file should be corrected through a planning PR before it is executed (code PRs never edit plans); if it is
  not, its executor will look for a field that does not exist and has to work out the rename itself.
- **The TODO entry "Reconsider where ACP prompts queue"** mentions queues lost on a session switch, which PR 03 fixes. I
  left the entry unchanged; you may want to drop that clause. The rest of the entry still stands.
- **Possible follow-up: try held Ctrl+C on a Mac build** (a devbuild), since that path was reviewed but never run.
- **Unrelated, found in passing:** clippy fails on main for the helm (an unused method in its notifications code) when
  it is built together with the helm client. Whoever next touches the helm's notifications should fix it.
- Possible follow-up tests, not added. Each covers behavior that holds in the code today, so the risk is a later
  regression going unnoticed rather than a current bug:
  - a viewer connected before a Restart is disconnected before the new run starts serving (the run guarantee above
    depends on it; tested only indirectly);
  - attached files on a queued prompt at a replacement (low risk: the draft's files are separate and stay);
  - the run binding when the connection drops before the app has applied its first snapshot (low risk);
  - a send from before `/clear` across a replacement (low risk);
  - the Mac Ctrl+C path exercised on Linux runs (a test option that applies the Mac key rule on any platform exists, but
    on Linux the platform's Copy shortcut takes Ctrl+C before the Mac rule sees it; see "Skipped" below).

### The PRs

- #5341 (`plan/queued-prompt-delivery/01-stale-escape`): Escape acts on the queue as drawn; queue and key rules
  (R-ATSYP, R-DBDAA); docs, changelog, triage bookkeeping.
- #5348 (`plan/queued-prompt-delivery/02-run-bound-queue`): snapshots name their run (protocol 105); the app discards a
  queue on replacement with a note; queue, recovery-note, snapshot and viewer rules (R-ATSYP, R-A70GF, R-6A50T,
  R-ZE9PQ); end-to-end test, docs, changelog, triage bookkeeping.
- #5353 (`plan/queued-prompt-delivery/03-keep-queue-on-switch`): park a session with queued work across a switch;
  session pane rules (R-CZFGC, R-89Q4W, new R-75PZX); docs, changelog, triage bookkeeping.
- #5360 (`plan/queued-prompt-delivery/04-refusal-beside-note`): refusals in their own row beside the note; setting
  changes keep the note (R-A70GF); docs, changelog, triage bookkeeping (also narrows the review-queue item on the agent
  editor's attachments and refusals, whose refusal part this fixes).
- #5364 (`plan/queued-prompt-delivery/05-held-key-once`): Escape and Ctrl+C act once per press in the editor (R-DBDAA,
  R-ATSYP, R-17VXP); docs, changelog, triage bookkeeping.

### Checks run, reused and skipped

All test runs went through the recorder; ids are recorded nextest runs.

- Run after the final rebase onto main, on the code as it lands (only spec text changed after these):
  - `cargo check --workspace --all-targets`.
  - Run `02b746cb-a459-4acc-9be4-c015e396bd73`:
    `cargo nextest run -p farhelm-proto -p farhelm-supervisor -p farhelm-helm-client -p farhelm-gui --lib -E '(package(farhelm-proto) & (test(/direct_agent::tests/) | test(/protocol_version_is_pinned/))) | (package(farhelm-supervisor) & test(/direct_agent::(checkpoint|runtime|transcript|acp)/)) | (package(farhelm-helm-client) & test(/fake::terminal|terminal::tests::direct_agent/)) | (package(farhelm-gui) & (test(/direct_agent/) | test(/terminal::set/) | test(/^components::/) | test(/focus/) | test(/^actions/) | test(/session_pane/) | test(/session_list/)))'`:
    1725 passed.
  - Run `fc832c23-f9ac-43c3-a764-89269daa6f0d`: `cargo nextest run -p farhelm -E 'test(/direct_agents::/)'`, the
    end-to-end direct-agent tests: 21 passed (one unrelated test reported a skip for a missing zsh).
  - `scripts/spec-for check` (0 errors), `releasing/check-changelog.py format`, `scripts/check-agents-md.py` and
    `dprint check` on the changed Markdown, also after the last spec edits.
- Also run on the final stack: `cargo fmt --check`;
  `cargo clippy -p farhelm-gui -p farhelm-proto -p farhelm-supervisor --all-targets -- -D warnings`, clean; the
  test-sleep checker. `cargo clippy -p farhelm-helm-client` cannot run here because it builds the helm, which fails
  clippy on main on an unused method outside this stack; the helm client's only change is its fake terminal's snapshot
  field.
- Superseded by the runs above, kept as each PR's own evidence: PR 01 `3559aaad-2162-420f-85cc-d4da541672bc` and
  `dc82dcb8-adf4-4094-b44a-d927c546e157`; PR 02 `aa1fb58d-45a1-4b67-8e56-b578a8bbafa4`; PR 03
  `c113894a-949a-4e3d-9946-f09dee5c4888` and `f7424215-7d88-4630-934b-b641b625143e`; PR 04
  `d53da7c6-389b-4fa6-9f52-f943dfd69da7`; PR 05 `399614e2-938f-42b9-b9ee-909d37a8352d` and
  `e027e35c-8baf-47e1-ba9f-af4a839a88f3`. All passed.
- Deliberately failing runs, to show the new tests catch each bug (each change reverted): PR 01
  `c9b5f49c-228a-48f9-8f70-c47cfb6a401b`; PR 02 `cea5c917-f2de-4948-9135-94c06c228aec`; PR 03
  `f98f6db1-aebc-47f1-9a61-55c37db97212`, `3eae3082-493e-422d-82a1-f9c0a055aa10` and
  `c7e63fc7-211b-4b08-b29a-b702691ab3ce`; PR 04 `03ceb077-ff5c-4fae-a405-9fff176e65ff`,
  `0b738745-7e45-4327-b963-1f695501f1f1` and `b8ef0c72-545e-46eb-84fd-1690079d58c6`; PR 05
  `a4624664-4dc9-4479-a1cd-40d8cb70d27a`.
- Failures during development, each fixed in the same session (not flakes): `46b55b36-7eb0-41df-995c-3370cd88bce8` (a
  checkpoint test's literal snapshot lacked the new run field), `9fdf0808-9c1c-4ee7-bfd2-d5d3db04812e` (a test kept the
  parked view alive by holding it), `ee86ea7c-0160-463e-8d8c-aed44b51711b` (a test pressed a key before the frame, and a
  Mac-only test could not run on Linux).
- Skipped: any Mac run. The held-key tests run on both platforms, but every run here was on Linux, where Ctrl+C reaches
  the editor as the Copy shortcut. On a Mac it arrives as a raw key press, and that path's one-line held check was
  reviewed but never executed. CI runs only on demand and was not started for a draft stack.
- Skipped: the full test battery and desktop goldens (no golden scene covers the direct-agent view). The changes are
  confined to the direct-agent wire, the supervisor's snapshot and the desktop's direct-agent, session pane and editor
  code, all covered by the runs above.

### Review gate

- **Per PR, Opus 5.5 at high effort, general review:** nothing blocking on any PR. Fixes that came out of it include a
  raw key-press test for the early interrupt (01), discarding a prompt still waiting to be put back in the editor when
  the run is replaced (02), counting the uncertain-before-`/clear` note as work that keeps a session parked (03),
  keeping the note across a successful setting change (04), and a real held-Escape test against an open slash menu (05).
  One suggestion was tried and reverted: tracking prompts that waited unseen within a single frame (01), which added
  state for a race shorter than a frame and is now a documented accepted gap.
- **Per PR, spec-compliance review before each PR's first push with a spec edit,** re-run whenever a rule was added or
  rerouted: every round came back "fix in this work" or clean, and nothing needed you. Among the fixes: R-ATSYP kept the
  plain "cancels the running turn" promise beside the approved sentences (01); the snapshot rule (R-6A50T) states that
  input on a viewer connection reaches only the run its snapshot named (02); the session pane's half of a session-list
  rule moved into a new rule, R-75PZX (03); the recovery-note rule (R-A70GF) names every note a setting change leaves
  (04); R-17VXP explains where an owner-specific once-per-press check lives (05).
- **Whole stack, after the final rebase.** The rules this stack touches were too many for one reviewer, so the review
  ran as three reviewers, each reading one share of the rules in full; one of them (the lead) also checks the change as
  a whole and the rules no share covers.
  - Round 1: "fix in this work" from all three, all spec wording. R-ATSYP's new summary was broader than its detail, and
    two of its Escape sentences repeated each other; the desktop key rule (R-DBDAA) had the same summary problem and
    read as instructions rather than rules; R-17VXP's summary missed its new exception; R-6A50T's summary missed its new
    promise; the supervisor's rule on serving viewers (R-ZE9PQ) did not list a Restart among the events that disconnect
    a viewer. Each was fixed in the PR that introduced it.
  - Round 2: two reviewers clean; the third asked for R-ZE9PQ's summary to name the new disconnect, now fixed. The lead
    judged every edit the plan didn't list (the R-ATSYP held-key sentence, the R-A70GF setting-change paragraph, the
    R-17VXP detail, the R-75PZX move and the module manifest additions) as acceptable changes that do not need you, and
    found that the supervisor's lease and connection rules (R-QRXHP, R-VRJGZ) still hold. It also flagged the merged
    sentence in your approved R-ATSYP wording; the history entry now says so.
  - Round 3, only the reviewer with a finding (the change since round 2 was that summary clause and one history
    sentence): clean.

  Every rule the plan listed as must-honor complies, and every listed must-change edit was made. Record-only notes are
  in the sections above.

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was built, main had gained one other change, the plan
acp-viewer-step-order (#5363): the supervisor now sends a viewer each step of an Antigravity (ACP) agent's events as one
unit, so a warning about the viewer's own refused input can no longer land between a prompt and the start of its turn.
This plan relies on that ordering for its Escape and Ctrl+C rules, and the change only makes it hold more often. The run
this plan adds to the session snapshot goes out when a viewer connects, never through those batched steps, so the
batching cannot drop or reorder it. Neither plan changed what the other's tests expect. Main's change bumped no protocol
version, so this plan's bump from 104 to 105 stands as built.

The rebase met text conflicts only in the triage outcomes archive and in the Antigravity (ACP) changelog fragment, where
both plans had added text in the same place. Both sides were kept: the archive holds the other plan's entry and then
this plan's five, and the fragment keeps the other plan's paragraph between this plan's paragraphs on Escape and on
queued prompts at a Restart.

#### Fixes made at landing

None.

#### Review

The cross-plan review found no interaction beyond the one above. Three spec-compliance reviewers split the rules between
them. All three found everything compliant, and nothing needed you:

- Every rule edit the plan listed was made, and the R-ATSYP sentences you approved appear as approved, apart from the
  merged sentence the report describes.
- The edits the plan did not list are a sentence in the direct-agents product rule (R-ATSYP) that a held key acts once
  per press, the setting-change paragraph of the desktop's recovery-note rule (R-A70GF), the keyboard rule's
  clarification (R-17VXP), the session pane's new rule R-75PZX, and the supervisor rule saying a Restart detaches
  viewers (R-ZE9PQ). Each is feature-level or module-level, records your triage decision or behavior that already
  existed, and needed no approval.
- The protocol bump is required: the snapshot's new run field is required, so an older peer must not connect.

#### Possible follow-ups

The report's open questions stand, the first above all: whether a queued prompt the app sends on its own should count as
your attention. The reviewers add these, none of which blocks anything:

- A test that a viewer connected before a Restart of an Antigravity (ACP) session is disconnected before the new run
  serves, and that nothing it sends reaches the new run. Two rules now promise this (R-6A50T and R-ZE9PQ), and the
  report already lists it as an untested guarantee.
- The supervisor's history of its direct-agent rules has no entry for the R-ZE9PQ edit, unlike earlier edits of it.
- The keyboard rule (R-17VXP) could name the two new held-key tests as what enforces it, and the protocol rule on a
  prompt and its turn start (R-6A50T) the two tests #5363 added.
- The module manifest entry that claims the saved-session view fixtures gives as its reason that they are never
  regenerated. In practice they are now extended by hand whenever the snapshot gains a field, which their test allows.
  That reason could say so.
- R-75PZX could say that a session kept connected out of view waits out the normal reconnect delay when its host comes
  back, which the report mentions.

#### Checks

Everything below ran at the rebased tip (`89b1a5fb`). The merged heads differ from it only in queue bookkeeping under
`plans/`, which no test reads: main and the tested tree have no difference outside `plans/`.

Run on the test worker, an arm64 (aarch64) Ubuntu machine:

- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`: no warnings but the unused notification-settings
  method main already has, which is why they ran without `-D warnings`;
- `cargo build -p farhelm --locked`: built;
- the whole workspace suite through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop`): run
  0f41cbb9-4fee-413a-99b9-9d90974fb58a, 10,077 passed. One test printed a runtime `SKIPPED` and returned early, which is
  missing coverage, not a pass: a login-shell check that needs zsh, which the worker lacks. It covers nothing this plan
  changed. The executor ran only the direct-agent selections of the four changed crates and the end-to-end direct-agent
  tests, so this is the first run of everything else against the protocol bump;
- the doctests of the protocol, supervisor and desktop GUI crates, through the recorder
  (`cargo test --locked --doc -p farhelm-proto -p farhelm-supervisor -p farhelm-gui`): run
  9fc2a855-b9eb-4800-a097-22be7baa5085, exit 0. The GUI's five doctests are marked ignored and the other two crates have
  none, so this run only shows they compile;
- the desktop app's end-to-end smoke test through the recorder (`scripts/gui-e2e-smoke.py`, built there): run
  5e9a5cee-6894-4e85-883b-ac75881ef52f, 48 of 49 steps passed. The paste step is skipped on Linux by design. It covers
  session switching, the quick switcher and typing into terminals, which the plan's parking and editor changes touch,
  but not the agent editor of an Antigravity (ACP) session, which it does not open.

Run locally at the same tip:

- `python3 -B scripts/spec-for check`: 0 errors;
- `cargo fmt --all -- --check`; `python3 releasing/check-changelog.py format`; the test-sleep check
  (`python -B scripts/check-test-sleeps.py`); `python3 scripts/check-agents-md.py`: all passed, and the instructions
  check reported only the warnings main already has;
- the GPUI screenshot goldens through the recorder (`scripts/check-gui-goldens.py`): run
  814c74e2-4ec8-4fb3-923f-04d07d96bb74, every picture unchanged. No golden scene shows the agent editor, so this shows
  only that the shared text input's change draws nothing differently elsewhere;
- the docs website build (`bun run build`), since the plan edits two docs pages: built;
- `dprint check` passed on every changed Markdown, JSON and TOML file except `TRIAGE_OUTCOMES_ARCHIVE.md`, which is
  already unformatted on main. The plan only appends to it, and its appended entries are formatted.

Reused: the executor's deliberately failing runs listed in the report, which show each new test fails without its fix.
The landing changed neither the tests nor the code they check.

Skipped:

- the tests of the desktop app's startup crate (`farhelm-desktop`: the app's process, startup and updater, which the
  workspace run leaves out) and the app's lifecycle run: that crate did not change. The desktop code this plan did
  change (the agent editor, session switching and keeping sessions connected out of view) lives in the GUI crate, which
  the workspace run, the smoke test and the goldens covered;
- the real-agent tests, which spend vendor turns and are opt-in;
- any Mac run, so the Mac path of a held Ctrl+C is still reviewed but never run, as the report says;
- hosted CI, which runs only on demand.
