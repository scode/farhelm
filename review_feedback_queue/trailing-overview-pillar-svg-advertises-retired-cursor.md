# Overview pillar SVG still advertises built-in integration for retired Cursor agent

Reviewed commit: d09757501c59be5bbea904d1c756972ada7f19df

## TLDR

The "Any agent" feature card rendered into the README and docs Overview page still advertises "Built-in integration for
Claude Code, Codex, Cursor, Pi, and more", even though Farhelm no longer offers Cursor and refuses new Cursor launches.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Overview pillar SVG still advertises built-in integration for retired Cursor agent

Reviewer record `agent-host-and-spec-docs-tooling/f1` (finding, log line 1); location:
`website/scripts/render-svgs.mjs:238-240`.

- Reviewed commit: `d09757501c59be5bbea904d1c756972ada7f19df` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

- In commit d09757501c59be5bbea904d1c756972ada7f19df (#5672, explicit rewrite of the Overview page, README intro, and
  intro SVGs), `website/scripts/render-svgs.mjs:238-240` was rewritten to: `"Built-in integration for Claude Code,"`
  `"Codex, Cursor, Pi, and more (depth varies"` `"by agent), plus any custom command."` and rendered into
  `website/src/assets/intro/pillars-dark.svg` and `website/src/assets/intro/pillars-light.svg`.
- Per `CONTRACT/harness-cursor.md` (`R-WQSFF`, `R-9BQA6`, `R-HPYP7`), Farhelm no longer offers Cursor as an agent type
  or command declaration (existing sessions only stay readable until replaced, and
  `website/src/content/docs/docs/agents/cursor.md` explicitly states that Farhelm no longer offers Cursor for new
  sessions).
- `CONTRACT/global.md` `R-VY0JW` allows the Overview/README hook to describe the main path without listing caveats for
  other agents, not to claim built-in integration for an agent whose launches are refused. This is not out-of-scope docs
  staleness from a code change because #5672 specifically targeted the Overview page and
  `website/scripts/render-svgs.mjs`.
- Verification: compare `website/scripts/render-svgs.mjs:238-240` and
  `website/src/assets/intro/pillars-{dark,light}.svg` against `CONTRACT/harness-cursor.md` (`R-WQSFF`) and
  `website/src/content/docs/docs/agents/cursor.md`.
- Fix: replace `Cursor` in `website/scripts/render-svgs.mjs:239` with an active built-in agent (for example `OpenCode`,
  `Goose`, or `Muse`) or drop it from the list, and regenerate the intro SVGs with
  `node website/scripts/render-svgs.mjs` (note: per `website/AGENTS.md`, Overview/intro SVG copy changes require
  maintainer approval).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-host-and-spec-docs-tooling/f1` (finding), group `agent-host-and-spec-docs-tooling`, findings log line 1
