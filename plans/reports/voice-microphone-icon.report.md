### What this was about

Voice settings used the gauge for metered hosts as a placeholder. The chosen studio microphone now appears in the
Settings sidebar and Voice heading, next to Mic in the session details bar and beside the device name while recording.
Metered hosts keep the gauge. The drawing is original to Farhelm.

### Things you should know

The icon and gap add 17 pixels. When a microphone disconnects, the Unavailable picker can now wrap below the warning and
cover an extra row of terminal output until the warning clears. I kept the icon there because the warning stays
readable, the terminal keeps its size and shortening the cap on long device names wouldn't affect this short label. The
recording controls still fit with a permission request at 720×560. Labels, keyboard navigation and hover help are
unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#5869](https://github.com/scode/farhelm/pull/5869/changes) uses the microphone icon throughout Voice.

### Checks run, reused and skipped

- The recorded Linux GUI run (`cargo nextest run -p farhelm-gui --lib`, filtered to assets, settings, voice, session
  panes and direct agents) passed all 1,268 selected tests, including recording during a permission request
  (`8fd477eb-6fe0-48fa-94b1-8402a5bf4dd3`).
- I ran `check-gui-goldens.py --update` (`562cbff8-4fd5-41ec-ae09-ab32d34b34f1`), inspected light and dark changes and
  published 104 screenshots. The full comparison passed (`c6d37236-c77b-4fc8-be0c-72a4b02f2e74`).
- Clippy with warnings denied, Rust formatting, dprint, changelog format, TODO assignments and spec structure passed.
  The runtime checks and Clippy still apply to the code in `8ef4edc0`. Only two documentation comments changed
  afterwards. I rechecked formatting on that file and spec structure.
- I skipped live macOS capture and unrelated suites because this changes rendering only. The Linux screenshots exercise
  both picker variants directly.

### Review gate

Opus 5.5 high found no correctness issues. I kept the wrap described above and clarified the icon documentation. The
combined PR and whole-stack spec review was clean at `946ede6b`. No in-app wording changed, so the wording review did
not apply.
