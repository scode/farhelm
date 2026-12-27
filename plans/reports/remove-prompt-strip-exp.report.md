### What this was about

The `· exp` at the end of the line above the prompt looked like another measurement beside Antigravity's context meter.
The maintainer chose to remove it in both Antigravity (Farhelm) and Codex (Farhelm) and keep the other experimental
warnings.

### Things you should know

The marker is gone from the screen and from what a screen reader hears. Only queued prompts reserve space on the right.
When there's room, the context reading sits at the edge or one character before the count. In a narrow pane, the count
shrinks before a selected command gets cut, even if the agent hasn't reported any settings yet. Some compact views can
now show more of the key hint or give the settings more space.

Both integrations remain experimental. The launcher warning, Agent tab chip, first transcript notice and Settings
marking remain. Terminal sessions and shell tabs are unchanged.

### Open questions and possible follow-ups

No decision needed. For the direct agent experience effort, this finishes the shared layout change. I recommend
proceeding with just the already queued Codex model and startup notice plan. A model selection can still leave the
previous name or Unknown above the prompt. Confirming the selection for Restart and distinguishing routine startup
messages from failures require Codex-specific work outside this change.

The two-launch test supplies the same example context data to isolate layout. Codex doesn't currently supply that
reading. Steering has separate tests. A combined Codex steering and layout case would be useful if the next plan changes
how they interact.

### The PRs

- [#7052](https://github.com/scode/farhelm/pull/7052/changes) removes the trailing experimental mark above the prompt.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::|terminal::set::/)'`
  passed 1,413 tests on `3b68df6a` (`60ece34f-434f-40e2-b2d1-a254f4b53e3a`). These include both launch rows, empty and
  full queues, 320 px at maximum text size, open forms, ended sessions, the transcript notice and the Agent tab.
- The recorded full `scripts/check-gui-goldens.py --update` run (`eb26fd36-7bad-4f68-b48a-57f3e2f08630`) changed 94
  scenes in both themes. I inspected all 188 changed regions, grouping identical before-and-after pairs. Only the
  intended prompt area changed. I published the references and verified `--scene 'direct-agent-*'` on `396a3cff`
  (`111eb395-aea4-4b68-9058-be76bd36af39`).
- Reused those runs because only the screenshot manifest and Markdown changed after the tests, and only Markdown after
  the comparison. Rust and Markdown formatting, spec, instruction, changelog, TODO and test-delay checks passed. The
  spec checker reported 371 warnings and no errors. Skipped unrelated runtime suites and live agent launches because
  this change only affects drawing in the desktop app.

### Review gate

Opus high found two text issues. The contracts were reformatted and the changelog no longer implies that Codex provides
a context reading. Whole-plan spec review and Gemini 4 Neon high wording review were clean at `457f5e8d`.
