# Context beside the prompt

## What this was about

Antigravity could report how full the context window was, but Farhelm discarded the reading. You asked to keep the gauge
visible even below the warning levels. Antigravity (Farhelm) now shows the last reported percentage beside the prompt,
with eight segments where they fit. Hovering shows the exact token counts.

## Things you should know

- The percentage turns amber at 75% and red at 90%. Both colors and counts can go back down. Neither color predicts when
  the agent will compact the conversation.
- Settings, shortcuts and the queue keep their space. The segments disappear first, then the percentage. Screen readers
  can still read the counts. Help stays fixed while open and gives way to requests and forms.
- Restart, a conversation or model switch, and lost output need a fresh reading. An unsuccessful clear keeps the old
  one. The reading can be absent if the agent advertises more settings or commands than fit in a live update.

## Open questions and possible follow-ups

No decision needed. This update reports window usage and capacity. It gives no input and output totals or confirmed
compaction threshold, so Farhelm leaves those out. The Codex and Claude previews are outside this plan. Their counts and
thresholds need separate verification.

## Pull requests

- [#6749](https://github.com/scode/farhelm/pull/6749/changes) shows Antigravity context usage beside the prompt.

## Checks run, reused and skipped

On Ubuntu x86-64, the recorded run `13f245cf-c6f0-465b-afa5-c49ae28bae01` passed all 1,690 selected tests on the PR tree
at `b9ea7cae`. No runtime skips. I ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm-proto --lib -E 'test(direct_agent::) | test(layers::) | test(components::)'`
to cover updates, old readers, reconnects, size limits and the shared hover behavior. I compared the gauge dimensions,
thresholds and rendered fit tests against the approved mock.

An early build caught missing fields in test fixtures. The first recorded build (`cb83c1c0-635b-4c1b-b26d-433d90b2a5e2`)
caught two incorrect test helper calls. Run `a2b2fa63-2d77-4295-8a23-cd636ca5030a` failed because a form button could
show its own help under the pointer. The corrected test distinguishes that help from the context reading and passed
alone (`bc856777-8c4d-456c-a1d9-5928107aae0e`). The broader selection passed (`17193f68-3b27-414b-842a-4a3d7b17d879`)
before I added the first-frame regression test.

Rust and Markdown formatting, whitespace, spec structure and test delay checks passed. An earlier delay check timed out
and passed on rerun. I reused the instruction link and changelog format checks from `38e21f52` because no later edit
changed the file moves, headings or fragment. The full workspace and live agent runs were unnecessary. Synthetic reports
exercise the boundary values and resets directly, and the plan excludes live turns.

## Review gate

Opus High found no blocking issue. I kept the reading when it fits alongside the full history and added missing test
references. The spec review found that help could disappear even when it fit, then caught a one-frame overlap when the
reading disappeared as a request arrived. Both fixes went through independent delta review. Both reviewers verified the
final changes against the specs. Gemini 4 Neon High found no wording issues.
