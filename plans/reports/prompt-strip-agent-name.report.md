### What this was about

Two agents can use the same model. The prompt strip emphasized the model and gave no clue which agent would take the
next message before settings arrived. As requested, the strip now leads with the session's agent. Codex or Antigravity
appears in bold green, followed by Model, Effort and Permissions in matching light text.

### Things you should know

The name comes from the launch, so a pending model change leaves it in place. A picked command still comes first and
names its owner separately. Switching sessions or replacing one takes the new launch immediately. Reconnecting keeps the
name even if the session briefly drops out of the list.

With less room the logo moves above the name. The queue count and settings labels stay visible. At maximum zoom in a 320
px pane with a picked command, three settings and 16 queued messages, even a shortened name won't fit. The strip still
announces the full name to a screen reader.

### Open questions and possible follow-ups

I recommend stopping here. A pending choice stays distinct from the agent taking the message, and the name survives
ordinary compact layouts. The most crowded case shows the limit of two rows. Keeping the name visible there would take
room from other controls or the draft, outside the agreed layout.

The “Work in a session” guide still lists only the three settings and says pending choices appear below the editor.
Codex shows them in the strip above the editor, beside the agent name. Leave both corrections for the next docs refresh.
This plan covers the desktop strip only.

### PRs

- [#7120](https://github.com/scode/farhelm/pull/7120/changes) identifies the session agent above the prompt.

### Checks run, reused and skipped

- On Linux, ran `cargo nextest run --locked -p farhelm-gui --lib` for direct agents, session panes and agent mappings.
  At `d73a5171`, 1,644 of 1,645 passed (`a512bcbc-0df9-40d2-9cea-c91b3ea5b2ed`). One new test expected the strip to stay
  at the same screen height when steering appeared. It now checks the agent's position within the strip. The same
  command filtered to `the_strip_follows_the_hosts_selection`, `the_strip_names_the_pick_even_when_the_pill_is_cut` and
  `the_agent_name_leaves_permission_answers_uncovered` passed (`b270f05b-2e31-4ba0-918d-218929bda615`). All 1,646 passed
  at `90370db2` (`fc62dc91-2ee4-4c41-b9a0-c22d8a435133`).
- Rendered 826 screenshots with `python3 scripts/check-gui-goldens.py --jobs 16 --update` at `3a2d294d`
  (`903a0ece-5782-41c2-9051-5ddae14c8253`). Reviewed the strip in all 192 changed pictures and compared wide and narrow
  views in both appearances with the approved mockup. Only screenshot references and a written rule changed afterward,
  so the renders, Rust formatting, changelog and delay checks still apply. Rechecked instructions, Markdown formatting
  and specs at `406adece`. The spec check passed with 370 existing warnings. The written rule has no effect on the
  tested code.
- GUI Clippy completed with one existing warning. Treating warnings as errors failed on the protocol's large output enum
  and, with dependencies excluded, on an unnecessary clone in an action note test. Both sites match the base revision
  and are unrelated to the strip, so I left them alone. Some worker commands were interrupted before returning results.
  The final run covered all 120 GUI lint examples and 16 checker tests.
- Skipped live agent and launcher runs. Pane tests use the replacement sessions published by a simulated helm to verify
  the first frame before settings arrive. Launching and the protocol are unchanged.

### Review gate

Independent review led to aligning the green point with its outline, keeping the command and agent together in the
existing accessible text formatter and testing name truncation and hover help over permission requests.

The full spec review found one missing exception for reconnects. The written rule now lets the same session view keep
its last known agent and logo only while its listing is absent. Both reviewers verified the correction in a separate
delta review. The in-app wording review found no issues.
