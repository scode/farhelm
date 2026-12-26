### What this was about

A chat edit could silently lose everything after the 64th part. Small files left room that a longer edit couldn't use.
When the difference was far along a line, the two excerpts could look identical. The counts above the edit described
just what was left.

The supervisor now shares the room, lines up long excerpts around the first difference, and counts the whole edit before
cutting it. The chat view marks a shortened edit beside its totals, counts missing parts and puts a note under each
affected file. Approval details still show the whole action.

### Things you should know

- A narrow pane gives up the counts before the warning. A command's exit status takes priority even over the warning.
  Copy and screen readers keep the full summary.
- Older chats say “partial” when there's evidence of a cut but no original totals. Nothing identifies parts older builds
  dropped silently. An agent that ends its output with the exact old warning can also trigger “partial”.
- With too little room for both markers and the differing character, the excerpts can still look identical. The warning
  remains. An ambiguous link at either cut stays inactive because a fragment could point to another file or host.
  Literal marker text at the edge of a shortened edit can also suppress a link.
- The protocol changes so older viewers cannot silently treat these excerpts as complete. Existing saved conversations
  remain readable.

### Open questions and possible follow-ups

No decision needed. As agreed, this went ahead before triage of the separate report about two distant edits looking like
one rewrite. The counts still follow that display. Changing the comparison could require revisiting the counts and
excerpts. That report stays in the queue.

### PRs

- [#6844](https://github.com/scode/farhelm/pull/6844/changes) carries whole counts and identifies missing changes.
- [#6846](https://github.com/scode/farhelm/pull/6846/changes) shows the warnings and keeps link fragments inactive.
- [#6852](https://github.com/scode/farhelm/pull/6852/changes) shares room across files and restores older excerpts.

### Checks run, reused and skipped

- On Linux, 1,619 protocol, supervisor and chat tests passed on the first PR. The final viewer and grid run passed 1,195
  tests, including narrow rows and excerpt links. Focused failures for tight excerpts and clipped links were reproduced
  and passed after repair.
- Reused 705 supervisor and protocol tests at 9e9b8906 for unchanged behavior, with all 90 transcript and restore tests
  rerun at 09cf710f after the last excerpt fix. This includes the saved conversation fixtures through format 10. Later
  changes touched viewer links and spec text only. Chat screenshot comparisons passed at 8a4e9d53. The later link cases
  aren't in those scenes.
- Formatting, Clippy, spec, instruction, test-delay, changelog and TODO checks passed. Existing warnings remain. Skipped
  unrelated suites and live agent runs because the changed paths are covered with saved and synthetic input.

Recorded Linux x86-64 runs used `cargo nextest run --locked` with four slots and no retries except for the separate
screenshot command.

- Protocol pin and chat across three crates, `-E 'test(/direct_agent::|protocol_version_is_pinned_at_121/)'`,
  ed705c9b-2955-4c66-b2fc-71958077e955.
- Supervisor and protocol, also covering service calls,
  `-E 'test(/direct_agent::|core::tests::direct_agents::|protocol_version_is_pinned_at_121/)'`,
  199b7f59-b230-42ec-9da0-ad738d480f25.
- `-E 'test(/direct_agent::transcript::|direct_agent::checkpoint::/)'`, cbcebd88-669b-419a-a9bf-7560983bfcaf.
- Viewer and grid, `-E 'test(/direct_agent::/) | package(farhelm-grid-model)'`, 9b0c495b-049b-445a-8396-c7eaba4351c2.
- `python3 scripts/check-gui-goldens.py --scene 'direct-agent-*'`, c2a9b8ca-bd04-4492-ad99-3cb576d49422.

Focused runs below give the failure first and the pass after its fix. Each reproduced the reported case.

- `-E 'test(long_replacements_start_together)'`, tight space, 4ae78f27-1ccd-45b0-9fff-726f60ef03fd →
  042b0a77-34cd-4195-aaee-7f34586bbd90.
- `-E 'test(an_excerpt_does_not_link_fragments)'` with successively added cases
  - File fragments, defb14b3-f767-4bba-9b6d-610c55d1b7fb → 0ce6ca6a-331d-45ea-9ed4-013091acf7d0.
  - Punctuation, 41e1282d-3210-4444-97f4-3ee7d9b6c0b0 → a8dbac5d-9e6c-4b46-b4fe-3f5004a31fb9.
  - Quoted addresses, 508d38f0-8d41-44be-b14b-9ac3a765c0ad → 55b355fa-b32e-4c72-9371-4eddedb67b10.
  - Nested addresses, 023dc6f0-30fe-464f-8cc9-6ca32cf5bb88 → f4922393-4dd5-4d1c-9a62-9b0520aeb3bf.

### Review gate

Opus at high effort reviewed each PR. The first was clean. The later reviews led to a clearer collapse label, a stronger
narrow-row test and fixes for sharing room and keeping older parts that fit. The per-PR spec reviews cleared the first
PR, led to a local clarification on the second and verified the third through a delta review. Whole-stack review found
two further spec clarifications and ambiguous links in excerpts. Follow-up delta reviews verified the repairs. Gemini 4
Neon at high effort found no wording issues, including the hover help “Show all available lines”.

### Landing

#### What else landed

Nine plans landed together in this round, this one fifth. The others are `active-downloads-list`,
`background-file-uploads`, `menu-escape-focus-and-waiting-forms`, `chat-malformed-requests-and-transcript`,
`recipe-reconnect`, `close-chat-speech`, `close-dialog-scroll` and `close-request-length`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840), `approval-card-focus-and-shortcut`
  (#6815, #6824 and #6833), `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841) and
  `bulk-action-prompts-and-marks` (#6827, #6831 and #6839).
- `delete-trash-and-bell-notices` (#6816, #6820, #6825, #6834, #6837 and #6843) and `chat-restart-and-helper-cleanup`
  (#6830, #6836, #6838 and #6849).
- Records of the product council's advice and of your decisions on findings (#6854 and #6855) and a TODO entry (#6858).
- Changes to the instructions for agents, to the tool that checks them and to a tool that counts review costs (#6859,
  #6866, #6874 and #6876), and plans for 59 of your review decisions (#6863).

`chat-malformed-requests-and-transcript`, just before this plan, also changes what the host sends to the app, and both
had taken protocol number 121. The landing gave this plan 122, in the code, its tests, the history kept beside the
rules, and the text of #6844. It also filled in this plan's new values in a test of the other plan, which didn't compile
without them (#6844).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all nine plans of the round against each other and against what main gained. They found no bug that
needs fixing now and nothing that needs a decision from you.

Two rules didn't say that a link stays inactive when it may go on past the cut, which this plan does. They do now
(#6846). Two more reviewers, who hadn't seen the first review, read this change and agreed with it. After that the
landing named an existing test as the check of one of the two rules. Nobody else reviewed that line.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- Where the report says that the protocol changes, the number is now 122. Two of its test commands name
  `protocol_version_is_pinned_at_121`. The test is now `protocol_version_is_pinned_at_122`.
- The rest still holds.

#### Leftovers

From the report, all left by the executor:

- An edit that changes two lines far apart still looks like one large rewrite, and the counts above it follow that. You
  agreed that this plan goes ahead of that finding, which is in the queue (`distant-edits-drawn-as-rewrite`). Changing
  it later may mean changing these counts and excerpts again.
- With very little room, the two excerpts of a long line can still look the same. The warning that the edit was
  shortened stays. The plan accepted this, because the markers and the difference don't both fit. Nothing tracks it.
- If a shortened edit happens to contain the words of the marker itself at its edge, a link next to it stays inactive.
  Farhelm can't tell those words from its own marker, and a wrong link could open another file. Nothing tracks it.
- In chats saved before this change, an edit can have lost parts without any sign of it, because nothing was saved that
  shows it. The other way around, an agent whose output ends with exactly the words of an old warning makes a complete
  call say "partial". The plan accepted both. Nothing tracks them.

From the landing's review:

- The marker in a shortened line says how many bytes were cut. When an edit has to be cut twice, first because its text
  is too long and then because the whole call is still too large with its file paths and special characters, the number
  can be too small. Farhelm already did this at the end of a text. The marker at the start of a line is new with this
  plan. The text shown is right and the edit is still marked as shortened, so the landing left it. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the nine plans of this round together, at commit 43815eae unless another is named. What lands is the
content of that commit. Merging gives the commits new ids. The first reviewers read commit 5cbf086e. After it, the
landing changed one test script, one comment in a test, three texts of rules or briefs and some findings, and nothing in
the app, the helm or the supervisor.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6753 passed, 19 are ignored by
  design (run 19950564-9bf0-450f-8a6f-abb05b82b36b).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run f08ff159-76e1-4b62-b410-89cf17b6bc02). Every
  step of the second passed (run 0ec4d8be-e7e5-429e-b172-9420c97f54f0).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7995 passed, 180 are
  ignored by design (run 20c38930-3f50-4d6a-8a07-ac84c200747c). One of them, `the_protocol_survives_a_login_zsh`, passes
  without checking anything where zsh is not installed, as here. This ran at ff2783a2, which differs only in a small
  change to the app that the landing took back, with its test, and in rule texts.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  4e82851f-5cc4-45a8-81f5-8daec2d8b924). This ran at 5cbf086e. The app's code is the same.

On the development machine, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the round's 19
commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
20408762-c765-417d-9949-be6e349e62c1), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files except the triage archive, which already failed it on main, and
`python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first clippy run, at edf7fe7f, stopped at a test that didn't compile because two of the plans meet in it. The
  landing fixed it (#6844).
- At 5cbf086e, one test of the first suite that drives the app failed because it expected the old words of the Replace
  form (run b4edd777-e263-4510-a930-8e208e87e4b0). The landing changed the test (#6868). The app's unit tests passed
  there (run 20509e5f-77ff-4aba-85cd-b36014d049f5), and so did the second suite (run
  e147a8d5-61e5-4333-a005-500d46c20aca) and the 98 tests (run 612fe103-b61b-494f-a8d4-b960d4ea1f3e).
- A build on a rented machine ran out of memory before any test started (run 48d344c0-c778-4ddf-973d-5d8d59ccaa98). It
  was repeated in smaller steps.
- The landing tried a small change to Downloads. Its own test first didn't compile (run
  3e1ac6d2-a7f6-4351-bb68-d6464eaf2919) and then failed, because the case it was for can't happen (run
  d7276e73-fd64-4471-8dfb-442443859eb4, the other 6753 passed). The landing took the change back.
- One of the 98 tests, `test_stop_tree_stops_every_process_under_a_matching_root`, failed once in a pass that wasn't
  recorded, on a very busy machine, and passed seconds later in the run above. It expects a stopped process to be gone
  at once. This round doesn't touch it, and TODO.md already lists the fix.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
