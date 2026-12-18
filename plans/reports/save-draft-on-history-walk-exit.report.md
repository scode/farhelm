### What this was about

In a directly integrated agent's prompt box (an Antigravity (ACP) session), pressing Up walks back through earlier
prompts and sets aside whatever the user was typing. Down past the newest entry brings that unsent draft back. Every
other way out of the walk threw the draft away for good, with no copy anywhere: sending a recalled prompt, running a
recalled `/clear`, `/model <choice>` or `/effort <choice>`, pressing Ctrl+C over a recalled entry, typing into a
recalled entry, or pasting over its command name. The TODO entry came out of the `prompt-history-drafts` review.

At planning (2026-12-17) you chose to cover all five of those exits, edits and pastes included, and for Ctrl+C over a
recalled entry to keep the cleared entry first and the draft after it, so Up brings the draft back before the entry. You
also chose no release note.

What the plan did: each of those exits now puts a non-empty unsent draft into the session's prompt history, the same
place a draft cleared with Ctrl+C already goes, so Up brings it back. Down still puts the draft straight back in the box
and adds nothing to the history. A send or command the app refuses, and Enter on a bare `/model` or `/effort` (which
only fills in the choices), do not end the walk, so the draft stays where Down finds it. An empty box at the start of
the walk adds no blank entry.

### Things you should know

- With prompts waiting, the draft is not always the very next Up after Ctrl+C. The history keeps its fixed order:
  earlier prompts, then kept drafts, then prompts the agent is holding, then prompts still on their way. The plan
  required that order to stay. So if the agent holds a prompt or one is still being sent, Up shows that prompt first and
  the draft one press later. The draft still comes back before the entry Ctrl+C cleared, which is the order you chose.
  The review gate found this. I kept the fixed order and worded the rule to say so, rather than moving drafts after the
  waiting prompts. A test pins the case.
- The kept draft is text only. Files attached to the box stay in the box (and go with a recalled prompt that is sent),
  never in the history, as for a draft cleared with Ctrl+C.
- A draft that held an agent command completed with Tab keeps that, so recalling it later still sends the agent's
  command; a `/clear` the user typed still runs Farhelm's `/clear` when recalled. A command pick the slash menu lost
  when the connection dropped is not kept with the draft, as the plan says, so a typed `/clear` recalled from the
  history is Farhelm's again.
- The saved draft lives in the open session view's memory, like a draft cleared with Ctrl+C; nothing is written to the
  draft kept for the app session.
- A neighboring plan in flight, `clear-put-back-banner-on-replace`, touches the same code for a different concern. The
  order for combining the two was agreed in both plans, and their behaviors do not conflict.

### Open questions and possible follow-ups

None.

### PRs

- #5686 fix: keep the unsent draft when leaving a prompt history walk (all of the plan: the code, 14 new tests plus
  history checks added to three existing walk tests, the spec edits, the TODO entry's removal and the changelog
  fragment).

### Checks

Run now, on the delivered commit:

- `scripts/record-test-run.py --runner nextest -- cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`:
  454 of 454 passed (run d6034556-d121-4bb8-b424-5471aabcc792).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`: clean.
- `cargo fmt -p farhelm-gui --check`: clean.
- `python -B scripts/check-test-sleeps.py` (isolated interpreter): 0 delays without a reason.
- `python3 -B scripts/spec-for check`: 0 errors.
- `python3 releasing/check-changelog.py format`: ok.

Run earlier on the first version of the commit, before the review gate's two fixes:

- The same direct_agent selection: 452 of 452 passed (run 74aa8584-ca48-43a5-91f7-40f1edc63f39).
- Two deliberate breakages of the new code, run through the recorder and then reverted, to show the tests catch them.
  When the code that saves the draft saved nothing, the 8 tests that expect a saved draft failed and the 7 tests for
  refusals and stepping back passed (run b6796eab-2957-4ca0-a094-6e3ff72c297e). When it dropped the completed command
  and saved empty drafts, both targeted tests failed (run 55961467-6204-4436-b4e3-fa64ecd827b5). These runs are not
  evidence of a pass.

Skipped: everything outside the GUI crate's direct-agent tests. The change is confined to one view's in-memory prompt
history, with no protocol, storage, supervisor or helm change.

### Review gate

- Code review gate (one fresh agent on GPT 6.3 Astra at medium effort, as the plan demands): two findings, both fixed.
  The first was the Ctrl+C ordering with waiting prompts described above; the rule's wording now states it and a test
  pins it. The second was a missing test for Up stepping back out once the history emptied under the walk; that test was
  added.
- Spec-compliance review (one review covering both the PR and the whole plan, since this is a one-PR plan): reviewed
  clean at the delivered commit. The four rule edits the plan listed are made: the summary line and the detail of the
  rule about the draft outliving the view (R-F8PMQ), the slash menu's handling of recalled text (R-51AQN) and what Enter
  sends (R-P8XKC). Three match the plan word for word. The detail of the draft-outliving-the-view rule ends with the
  ordering qualification above, which the review judged a faithful statement of two things the plan approved together,
  not a change needing your decision. Record-only notes: the plan's "recalled on the first Up press" is not literal
  while prompts are waiting, and the new entry in the spec's change history for these rules carries the UTC date
  2026-12-18 although your decisions were on 2026-12-17.
- User-facing text review: skipped. The stack adds or changes no user-visible in-app wording.

### Landing

#### What else landed, and how it met this plan

The plan's one PR (#5686) merged last of three plans in this round. The first, `clear-put-back-banner-on-replace`
(#5685), changes the same moments in the same prompt box. It concerns a returned prompt: one handed back into the box
after a dropped connection or a refusal, shown under a warning that it "is back in the editor". That plan makes the
warning go away when a recalled `/model` or `/effort` runs, or a paste over a recalled command name ends a history walk.
The second, `codex-profile-custom-commands` (#5684), changes Codex custom-command launches and shares nothing with this
plan. While the PR waited, main also gained plan-queue bookkeeping and two other PRs: #5682, which moved where the spec
keeps the rules for ntfy notifications and changed no code, and #5683, which changed where focus goes when you cancel
Checkout Trash's "Delete all" confirmation. Neither touches the prompt box.

The two prompt-box plans collided textually, and the landing merged them by hand in this PR, as both plans had agreed at
planning. Running a recalled `/clear`, `/model` or `/effort` now moves the draft you set aside when the walk began into
the prompt history, and the warning is then judged against the box as it is left. A paste over a recalled command name
likewise moves that draft to the history, and clears the warning when no attached files remain. Wording from the first
plan that said the set-aside draft is "dropped" or "left behind" (comments and two of its test descriptions) now says it
goes to the prompt history, which is what this plan makes true. The spec history keeps both plans' entries. Neither side
changed the wire protocol or a database schema.

#### Fixes the landing made

Besides the merge above: three comment paragraphs from the merge were rewrapped to the line limit, and one test's
failure message that still said the returned prompt is "left behind" now says it moves to the prompt history. These
change no behavior, so they did not get another spec-compliance review: the spec consistency check still showed 0 errors
and no new warnings, no file came under a new spec rule, and the direct-agent tests ran again afterwards (see Checks).

#### Reviews at landing

The spec-compliance review ran again at landing, on this PR with the hand merge, what main gained and the round's other
two plans. Outcome: compliant, with no fix needed. Every rule edit the plan listed is in place, and the reviewer checked
that the first plan's rule for when the warning goes and this plan's rule for keeping the draft agree with each other
and with the merged code. Its one note needing no action: a spec sentence about the slash-menu pick that a dropped
connection cancels does not say that leaving a history walk now moves the draft to the history without that pick; other
sentences of the same rules already say so. No change made.

The landing monitor's own cross-plan review, and an independent second reviewer, examined the hand merge line by line
against both plans' own changes and found it correct: no test of the first plan depends on the draft being discarded,
and no comment or rule still says it is. The second reviewer's two cosmetic findings are the fixes above.

#### Things you should know

When ending a history walk moves a returned prompt into the prompt history, the warning saying it is back in the editor
goes, as it should. Two consequences:

- If the warning also counted other returned prompts in the history, it now counts only those others, not the one that
  just joined them. Ctrl+C over a returned prompt already behaved this way.
- The moved prompt lives only in the open session view's prompt history, so switching sessions loses it, with no warning
  left pointing at it. Before this plan it was lost at once, so this is an improvement. A possible follow-up is to keep
  or re-announce such a prompt; the landing proposes none.

The landing changed no in-app wording, so the user-facing text review did not run again. The report's note about its
neighboring plan is now settled: both landed in this round, combined as described above. Its other notes stand.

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
hand-merged code: recorder runs 25fe200f-0a7d-4557-bc97-7c2d737f5e2e before the fixes and
13296a6b-4aad-463e-9b79-a9799d4dd887 after them, 465 passed each time.

Reused: the executors' test runs listed in each report. For `clear-put-back-banner-on-replace` and
`codex-profile-custom-commands` the rebase changed nothing in their own code, what main gained touches neither the agent
prompt box nor the supervisor's launch code, and the landing fixes changed only a rule sentence (the first prompt-box
plan) and a code comment (the Codex plan), both described in those plans' landing notes, so those runs still cover them;
the prompt-box plan's tests also ran again above. For `save-draft-on-history-walk-exit` the merge with the other
prompt-box plan changed its code, so the direct-agent runs above replace its executor's run for the merged result.

Skipped: every other Rust, JavaScript, desktop-bundle, installer and provisioning test, and the screenshot goldens. The
prompt-box plans change one view's in-memory state, covered by its tests above, and draw nothing new; the Codex plan's
launch path is covered by its executor's unit and end-to-end runs, which the landing's comment fix does not affect.
