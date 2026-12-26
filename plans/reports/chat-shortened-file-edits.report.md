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
