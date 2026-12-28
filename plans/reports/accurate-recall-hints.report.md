## What this was about

After a disconnect, a single unsent prompt could be in history without any hint about how to find it. In other cases the
note suggested Up even while the slash menu used it to select a command.

## Things you should know

For a single unsent message left in history after a disconnect, the note now says “Up browses history”. With the editor
available, press Up to recall the latest prompt and keep pressing to reach earlier prompts. It names history without
suggesting Up while the slash menu takes the arrows or a permission request waits over an empty editor. That request
stops a held arrow. A fresh press can still start browsing. Key behavior is unchanged.

The total includes every returned prompt, even when delivery is uncertain. Blank prompts without files count toward that
total but stay out of history. If only some prompts can be recalled, the note gives that count separately. Repeated
identical prompts can still share a history entry.

## Open questions and possible follow-ups

None.

## PRs

- [#7152](https://github.com/scode/farhelm/pull/7152/changes) updates the returned prompt note in Farhelm chat.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Returned prompt history' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`.
All 1,253 selected tests passed before and after the resize correction in `83a00c10-3c20-4b3f-b3a3-8a568ea2a33e` and
`dac112b3-6806-49b8-8d8b-af163f3175fe`. With the mixed return regression, all 1,254 selected tests passed in
`7288830c-ef85-40d3-9517-4ccb8fb188c3` and again after the wording edits at `28d075fd` in
`d77e093d-6aeb-4f6c-b8df-d8cccfa93673`.

I reran the checks on the final revision. The chat tests check the note and press Up as menus, permission requests,
drafts and forms change. I skipped unrelated suites and live agent launches because the change only affects the chat
display and the tests exercise the rendered editor with simulated returns.

Rust and Markdown formatting, whitespace, TODO, agent instructions, test delays and changelog checks passed. The spec
checker reported 369 warnings and no errors.

## Review gate

Opus found that a resize could leave the hint stale and that narrow window tests could miss a clipped hint. I refreshed
the note after layout changes and strengthened the display checks. The full spec review found that a group containing a
blank prompt could overstate how many prompts were in history. The independent follow-up spec review verified the count
correction at `9533c29f`. Gemini flagged a repeated phrase and a missing verb. I fixed both and verified those wording
edits locally.
