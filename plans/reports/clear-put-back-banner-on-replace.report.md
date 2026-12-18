### What this was about

In a directly integrated agent session (Antigravity over ACP), a prompt that a dropped connection cut off comes back
into the prompt box with a warning above it saying it "is back in the editor" (the back-in-the-editor warning below). An
earlier fix (#5656) made that warning go away once the prompt box no longer holds the prompt. Two paths still left it
behind, claiming a prompt the box no longer held:

- Selecting the returned prompt, typing `/model <choice>` or `/effort <choice>` over it and pressing Enter changed the
  setting and emptied the prompt box, but the warning stayed. The same happened when you pressed Up to bring back an
  earlier `/model <choice>` from the prompt history and ran it: while you browse the history with Up, the returned
  prompt is held aside and comes back if you press Down past the newest entry, and running the recalled command discards
  it.
- Browsing the history with Up to an earlier prompt that ran one of the agent's own commands, one whose name contains
  characters Farhelm shows in escaped form (an invisible text-direction character, say), then selecting it and pasting
  over it, ended the browsing and discarded the held-aside returned prompt, but the warning stayed. This happened even
  when the pasted text was identical to what was there. Only such names were affected: Farhelm remembers that it wrote
  the escaped name itself so Enter can send the real one, and a paste over it is handled on a path of its own. Any other
  paste or typing over a recalled entry is an ordinary text change, which #5656 already covered.

At planning you chose to fix both paths and to accept, as a recorded gap, that replacing the whole returned prompt with
other text in one step (Select All, then typing or pasting) outside history browsing keeps the warning, since the prompt
box never empties.

### Things you should know

- Both paths now clear the back-in-the-editor warning, but only when no attached files from the returned prompt remain.
  While its file chips are still in the prompt box, the warning stays, because pressing Enter would still send them. A
  refused setting change, and a bare `/model` or `/effort` that only fills in the choices, leave every warning as it
  was.
- When other prompts came back to the prompt history at the same time, the warning reads, for example, "The connection
  dropped before this prompt was confirmed; it is back in the editor. 1 more is in the prompt history (Up)." After
  either of these actions it now reads "1 prompt, unconfirmed when the connection dropped, is in the prompt history
  (Up).", the same as #5656 already did for the other ways the warning clears.
- Other warnings are untouched by setting changes: one naming a prompt beside your draft, one about a prompt that may
  not have gone through before `/clear`, and one about prompts dropped when a run ended.
- This PR adds a size exception for the summary of the direct-agent surface's contract (its promises to the rest of the
  desktop app): about 2.8 KB against the 2.5 KB cap on contract summaries. The plan expected room up to 3,072 bytes,
  which is the cap for the internals spec file each module also has. Keeping the summary wording you approved at
  planning needed the exception, which this module's internals file already has; the spec-compliance review called it
  necessary.
- After an identical paste, the agent session's pane explicitly asks for the screen to be redrawn, since such a paste
  reports no text change. Deliberately removing that request did not make any test fail: the prompt box's own paste
  handling already redraws the window, so the request is a safeguard. As far as I can tell the app behaves the same way,
  so users see the warning go at once either way. If the prompt box ever stopped redrawing on paste, no test would
  notice the warning lingering until the next keystroke.

### Open questions and possible follow-ups

- No regression test is proposed for the redraw safeguard above: the prompt box's own redraw on paste happens first in
  every test setup available, so a test cannot see whether the extra request is there.
- The separate case of the warning staying above a closed agent session, with no prompt box at all, is still its own
  queued review item, out of scope here as planned.

### The PRs

- #5685: retire the back-in-the-editor warning when `/model` or `/effort` empties the prompt box, or a paste ends
  history browsing. https://github.com/scode/farhelm/pull/5685/changes

### Checks run, reused and skipped

Run now, at the delivered head (commit 69a360ad): `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
`cargo fmt --check`, `dprint check` on the touched spec, TODO and review-queue Markdown (dprint does not cover changelog
fragments), `python3 releasing/check-changelog.py format`, `python3 -B scripts/spec-for check` (0 errors) and
`python3 scripts/check-agents-md.py` (0 errors) and `scripts/check-test-sleeps.py` (0 unannotated delays): all clean.

Reused tests, because the only changes since they ran were doc comments and the changelog entry's text, which no test
compiles or runs:

- `cargo nextest run -p farhelm-gui --lib` through the recorder, all passing. Run `26c665be-ca1a-486c-8be6-1a742439c7fa`
  covered the code and tests of commit 24943700 (the PR before its last two text edits): 53 tests of the
  back-in-the-editor warning, pastes and setting changes. Runs `da7c929e-7861-4e8e-b713-6944320fb660` (600 tests across
  the whole crate whose names mention notes, settings, pastes, history browsing, returned prompts or clearing) and
  `e47ffd1c-57a1-4a48-9fee-2cae3afb5e0e` (all 449 tests of the direct-agent module) ran on the uncommitted candidate
  before the review-gate fix, which only reworked the paste tests that the first run covers.
- Mutation checks through the recorder, each breaking the fix on purpose and expecting tests to fail: skipping the new
  clearing on setting changes and pastes failed all five targeted tests (one run per test:
  `a0080dff-981a-4b08-b5a2-3efc9958caf6`, `48b77912-1275-4029-9243-2ea2f477611b`,
  `e52eb477-964f-4359-afeb-c407498e50e8`, `1ab90f92-bd5e-4ec7-8ef6-5c122ca82dd1`,
  `0f2f3d7f-6c65-4d10-a83b-520e6bfea087`); moving the check so it judges the held-aside returned prompt instead of the
  emptied prompt box failed the test that runs a recalled `/model` (run `10f8aae5-82bf-4ae4-94c4-a2c2a23f3210`);
  removing the redraw request was not caught (runs `1294a655-4fb4-44c6-939e-5e52d41a2768` and
  `b0f8273e-5cda-49bd-83d9-1045da7e2363`; see above).

Skipped: the user-facing text review, because no in-app wording changed (the warning texts quoted above already existed
since #5656; only when they show changed); desktop, installer and other crates' tests, because the change is confined to
the direct-agent session pane's in-memory state.

### The review gate

- Code review (gpt-6.3-astra, medium): no correctness issues. One low finding, that each paste case was tested against
  only one outcome, was fixed by testing both the identical and the changed paste for whether the warning clears and for
  how many other prompts it still says are in the history.
- Spec-compliance review (one review covering both the PR and the whole stack, as this is a one-PR plan): reviewed, then
  corrected locally. The review found the PR clean, with notes only. Acting on two of them, I updated a stale doc
  comment describing when the warning clears and shortened the changelog entry. Both were text changes, checked locally,
  and neither brought any new spec rule into scope, so no second review was needed.

### Landing

#### What else landed, and how it met this plan

The plan's one PR (#5685) merged first of three plans in this round. The other two landed right after it:
`codex-profile-custom-commands`, which changes how Codex custom commands launch and shares nothing with this plan, and
`save-draft-on-history-walk-exit`, which changes the same moments this plan handles. Both plans act when you leave
history browsing in a directly integrated agent's prompt box. This plan makes the back-in-the-editor warning go away
then; the other keeps the draft you had typed before pressing Up in the prompt history instead of discarding it. Since
this plan landed first, combining the two needed no change to its PR (beyond the landing's own rule fix below); the two
were merged by hand in the other plan's PR (its landing notes say how).

While the PR waited, main gained queue bookkeeping and two other changes: #5682, which reorganized the spec for
notification settings and touched no code, and #5683, which changed where focus goes when you cancel Checkout Trash's
"Delete all" confirmation. Neither touches the agent prompt box or a rule this plan relies on. The rebase changed
nothing in the PR's own code; only TODO.md needed both sides kept. Neither side changed the wire protocol or a database
schema.

#### Fixes the landing made

One sentence in the rule this plan rewrote (R-A70GF). It said the warning goes once the prompt box holds neither text
nor attached files. During history browsing, though, the text that counts is the draft held aside, not the entry on
screen: removing the last attached file mid-browse clears the warning only when that held-aside draft is empty, which is
what the code and an existing test already do. The rule now says so. The fix was small enough that it needed no second
review: the spec consistency check still showed 0 errors and no new warnings, and no file came under any new rule.

#### Reviews at landing

The spec-compliance review ran again at landing, because main had gained a spec change and the round has three plans.
One reviewer covered the rebased PR, what main gained and the round's other two plans. Outcome: the one sentence above
to fix, otherwise compliant. The rule edits match what you approved at planning, and the gap you accepted (replacing the
whole returned prompt in one step outside history browsing keeps the warning) is recorded as decided. Its notes needing
no action: the PR adds a size exception for the contract summary (the report explains it), and with the other prompt-box
plan landed, a returned prompt held aside during browsing goes to the prompt history rather than being discarded, which
breaks no rule here.

The landing monitor's own cross-plan review, and an independent second reviewer, found no interaction with #5682, #5683
or the Codex plan, and checked the hand merge with the other prompt-box plan (see that plan's notes).

#### Things you should know

One thing in the report became untrue in this same round. The report says that running a recalled `/model` or `/effort`
from the history, or pasting over a recalled entry's escaped command name, discards the returned prompt held aside.
Since `save-draft-on-history-walk-exit` landed, that prompt's text (not its attached files) goes to the prompt history
instead, where Up brings it back, and the warning still goes away. Where the warning also counted other prompts handed
back, the count that remains names only those others, not the returned prompt that just moved to the history. Ctrl+C
over a returned prompt already behaved that way; no follow-up proposed.

The report's other notes stand, including the untestable redraw safeguard after an identical paste.

#### Checks

The round's three plans were checked together, stacked in landing order, so these checks cover each plan's own PR and
the merged prompt-box code at the top of the stack.

Checks run now, on the stacked PRs before and again after the landing fixes: `python3 -B scripts/spec-for check` (0
errors), `cargo fmt --check`, `dprint check` on the changed files, `python3 releasing/check-changelog.py format`, and
`python -B scripts/check-test-sleeps.py` (325 delays inspected, none lacking a rationale). On the test worker:
`cargo clippy -p farhelm-gui --all-targets -- -D warnings` before the fixes, and
`cargo clippy -p farhelm-gui -p farhelm-supervisor --all-targets -- -D warnings` after them (both clean); and the
direct-agent tests of the desktop app through `python3 scripts/record-test-run.py`
(`cargo nextest run -p farhelm-gui --lib -E 'test(/direct_agent::/)'`), which cover both prompt-box plans' tests on the
hand-merged code: recorder run 25fe200f before the fixes and 13296a6b after them, 465 passed each time.

Reused: the executors' test runs listed in each report. For `clear-put-back-banner-on-replace` and
`codex-profile-custom-commands` the rebase changed nothing in their own code, what main gained touches neither the agent
prompt box nor the supervisor's launch code, and the landing fixes changed only a rule sentence (the first prompt-box
plan) and a code comment (the Codex plan), so those runs still cover them; the prompt-box plan's tests also ran again
above. For `save-draft-on-history-walk-exit` the merge with the other prompt-box plan changed its code, so the
direct-agent runs above replace its executor's run for the merged result.

Skipped: every other Rust, JavaScript, desktop-bundle, installer and provisioning test, and the screenshot goldens. The
prompt-box plans change one view's in-memory state, covered by its tests above, and draw nothing new; the Codex plan's
launch path is covered by its executor's unit and end-to-end runs, which the landing's comment fix does not affect.
