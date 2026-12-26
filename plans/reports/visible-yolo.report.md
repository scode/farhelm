### What this was about

Pressing Enter on an agent in the session launcher could start it in YOLO while the form still showed Guarded. On a host
set to skip the YOLO question, the launcher could close before you saw the warning or had a chance to undo the switch.
The decision in triage was that the permissions you see must cover what you launch.

### Things you should know

When choosing an agent with Enter raises permissions, the first press selects it. You can change the mode or launch once
the new mode appears. A held Enter or a second press before the update appears cannot launch. This also covers the first
agent choice, which has no warning banner. When no mode is selected, including after a shell, the comparison starts at
Guarded. Switching to another Guarded agent still takes one Enter. Hosts that ask about YOLO still ask.

### Open questions and possible follow-ups

None for agent selection. The reviewer raised a separate possibility that a template might leave an unseen agent setup
behind the Command tab. They found no example. This plan covers Enter on an agent button and leaves switching tabs
unchanged.

### PRs

- [#6923](https://github.com/scode/farhelm/pull/6923/changes) Wait for a fresh launch action after a permission
  increase.

### Checks run, reused and skipped

- Recorded GUI library tests on Linux with four nextest slots and no retries. All 1,470 launcher and template tests
  passed at `0e9faaa6` (run `02809ed4-7242-4258-9c1e-2df67cbb0604`). Reused that coverage for unchanged template and
  launch paths. After review, all 78 launcher tests matching Enter, permission or hidden remembered mode passed at
  `59196aa8` (run `64efb9b5-e571-423b-b301-3ec99e6d5c0a`). The tests use a simulated helm with the host question
  disabled to check the outgoing launch.
  - `02809ed4-7242-4258-9c1e-2df67cbb0604` ran
    `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(launcher|templates)::/)'`
  - `64efb9b5-e571-423b-b301-3ec99e6d5c0a` ran
    `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::.*(enter|permission|hidden_remembered)/)'`
- GUI Clippy with warnings denied passed at `59196aa8`. Only the archive link changed afterwards. Rust formatting, test
  delay checks, changelog format, instruction checks, spec structure and whitespace checks passed. The spec checker
  reported 383 warnings. Repository-wide dprint flagged six files. The changed Markdown and the new archive entry pass
  separately. Left earlier archive entries and unrelated files alone because they predate this change.
- Skipped screenshots and unrelated suites because the change concerns keyboard dispatch and presentation timing without
  changing the layout.

### Review gate

Opus High reviewed the change. Corrected a needless second Enter for a hidden remembered mode, covered the default first
choice, reused the focus helper and clarified the docs. Verified the corrections locally and on the boat.

Spec review deferred to landing (#6855). Skipped the wording review because no in-app text changed.
