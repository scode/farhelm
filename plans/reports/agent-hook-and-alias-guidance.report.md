### What this was about

Grok Build and Antigravity asked to install hooks without explaining why Restart needs them. When replacing a session,
both answers sounded like ordinary launches. Separately, a shell alias that worked in a terminal could fail in the
launcher or after cloning a checkout with no hint why.

### Things you should know

The launcher, Settings and session reminder now call this **conversation tracking**. Restart needs to know which
conversation to resume. The prompt explains that setup leaves hooks installed on each host where you start the agent.
Skipping setup can leave Restart unavailable. In **Replace with**, both **Set up and replace** and **Replace without**
warn in their help that replacing deletes the original session and can stop background jobs. Shell help explains that
login-shell aliases and unexported functions are unavailable. Put programs on PATH or load functions in the command or
wrapper.

Strict Clippy blocked delivery. The landing monitor allowed the existing warnings for this plan alone, provided the same
checks on the untouched base and each draft found no new diagnostics. All three revisions produced the same failures.
This leaves strict Clippy failing. No lint setting changed.

### Open questions and possible follow-ups

The three reports could be addressed in the existing controls. I recommend keeping the effort open and planning the
disabled Restart explanation for Grok and the missing agent type explanation together next. Both concern what users can
do when Restart is unavailable, outside this plan's setup question. For a new Grok session the tooltip talks about
verifying records while Farhelm waits to identify the conversation. It could suggest sending a message and waiting for
the first reply. When someone launches Claude as a command with **Agent type** set to **None**, Restart describes the
agent as unsupported. The message could explain that Farhelm needs the agent type selected when launching the command.

The user guide still needs the updated labels and shell limitations. Code plans leave guide changes to the docs refresh,
so the drafts include a note for that pass.

### PRs

- [#7391](https://github.com/scode/farhelm/pull/7391/changes) explains tracking and the consequences of Replace.
- [#7395](https://github.com/scode/farhelm/pull/7395/changes) explains shell limitations where you enter commands.

### Checks run, reused and skipped

- Ran `cargo clippy -p farhelm-gui --all-targets -- -D warnings` on base `a4cecf1e` and drafts `509a9ae6` and
  `5edab350`. All stopped at the same large enum in the protocol. With `--no-deps` each found the same two large GUI
  enums and two unnecessary clones in tests.
- Ran `cargo fmt --check`, `dprint check …`, `git diff --check`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format` and `python -B scripts/check-test-sleeps.py` for formatting, references,
  the combined effort index and test rules. Passed with warnings.
- Reused `cargo nextest run -p farhelm-gui --lib -E …` covering launcher, replacement, template, reminders and Settings.
  An early filter was rejected before testing. The corrected consent run passed
  (`ca8af5a4-c146-4d2f-94be-63e28f2007b8`). All 436 selected tests passed on the original stack at `c5a4b0e1`
  (`5a0f3353-5a87-48f4-9a87-f4f7f7ea42d1`).
- Reused the visual checks from `scripts/boat/boat-tests.ts goldens … --update` for the setup prompt
  (`72fd57ea-8b74-45b6-801c-2a95cdc6a83e`, first draft before the reminder label edit), revised Grok reminder
  (`5d16d5f1-841a-4fb8-b9bc-367d62638975`, `2d5caf80`) and command help (`8b2ceea1-9ef6-46d5-b03e-823d53400f7d`,
  `46dfa80d`). The prior executor inspected both palettes.
- Skipped another runtime and screenshot run. Comparing both patches before and after rebase showed only adjacent index
  counts changed. Main's host guidance changed a separate SSH rule and separate screenshots. Startup, terminal,
  approval, chat and dictation changes left these controls alone.

### Review gate

Astra reviewed each draft at medium effort. The review caught missing screenshot references and clarified what the
wrapper runs and whether it expands placeholders. The three-part spec review led to local corrections to summaries and a
comment. Gemini 4 Neon reviewed the whole stack at high effort. Both wording suggestions were applied, clarifying who
asks next time and matching the reminder switch and error.
