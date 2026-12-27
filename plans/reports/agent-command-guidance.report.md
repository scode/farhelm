### What this was about

People running Farhelm commands could get an internal error with no useful next step. The tracking hint also left people
wondering why Restart was still unavailable after setup. The maintainer chose small wording fixes for 13 reports. The
commands, approval requirements and restart checks work as before.

### Things you should know

- `agent-help-prints-developer-notes.md` keeps implementation notes out of help and puts the working folder on the
  target host.
- `agent-command-outside-session-unexplained.md` tells people to run the command inside a session Farhelm started. An
  incomplete session still gets its specific diagnostic.
- `agent-manual-never-spells-spawn-command.md` gives the full command and shows how to reuse a launch with
  `farhelm spawn --inherit-agent --cwd DIR`. The manual already mentioned spawn in advice about permissions.
- `template-host-refusal-omits-host-option.md` explains why a reinstalled host can need `--host` even under the same
  name. The advice stays out of requests that would override a sandbox or container.
- `deleted-session-refusal-says-host-entry.md` explains that the session or its host may have been removed, without
  printing a session ID.
- `agent-checkout-refusal-mentions-preview.md` tells the agent to rerun the command to get another preview and to use a
  new idempotency key if it supplied one. The original conflict details remain available.
- `agent-template-name-taken-refusal-unclear.md` explains the name conflict when saving a new template and keeps the app
  instructions for managing recipe templates.
- `create-size-refusal-omits-first-message.md` names the first message and explains that encoded options count toward
  the size limit. The error never quotes the message.
- `trailing-hook-band-copy-misstates-opt-in-and-suppression.md` explains that setup takes effect when the agent next
  starts. That includes restarting an existing session. The × hides the hint for that session until Farhelm reopens or
  reconnects.
- `old-grok-restart-lacks-next-step.md` points an agent to a new session with `--agent grok-build`. The app keeps its
  own Replace with… advice.
- `grok-restart-reason-too-technical.md` shortens the explanation. Grok Build can report an ID before Farhelm verifies
  the saved conversation, so an ID alone still doesn't mean Restart is available.
- `global-post-clone-clear-says-this-host.md` aligns the command with Settings and explains when an unset folder
  prevents a checkout. A session's own sandbox or container can use its home folder. The global confirmation already
  distinguished hosts with overrides.
- `checkout-errors-use-unknown-names.md` uses the checkout folder and switch names people see in Settings.

### Open questions and possible follow-ups

I recommend stopping here for this group. All 13 examples fit the existing controls, and I found no other report fully
resolved by these changes. The next docs refresh can match the Grok and Antigravity guides to the longer switch label
“Set up conversation hooks on all hosts at launch”. Website edits were outside this plan.

### The PRs

- [#7005](https://github.com/scode/farhelm/pull/7005/changes) explains agent commands and how to recover from refusals.
- [#7015](https://github.com/scode/farhelm/pull/7015/changes) clarifies tracking setup and Grok Restart.
- [#7017](https://github.com/scode/farhelm/pull/7017/changes) aligns checkout commands and errors with Settings.

### Checks run, reused and skipped

On Linux x86-64, the final `cargo nextest run --locked` selections on `7d7131c1` passed with four slots and no retries.

- 282 command, protocol, helm, client and supervisor tests covered help, refusals, session lookup, checkout
  configuration, Grok and end-to-end launches (`219138af-86f7-47b5-874e-4c83b8794884`).
- 33 GUI tests covered Restart, tracking hints and checkout errors, including visibility after a failed save
  (`03bfd9c6-47f8-4fb3-b258-482b19c512dd`).

Earlier runs caught old expectations for an unavailable host (`c87d7281-9f94-4db2-bcca-64da78d80f62`), a saved
conversation opening (`8c8c38c7-74cf-40c6-a3d5-ce34001a67cc`) and an empty folder
(`86da9ccf-5268-421f-81d4-5df86ad8da9e`). Each passed in isolation after correction and again in the wider selection.

One tracking build (`70040cd7-b572-421b-9def-99e8a23f2385`) and two final combined builds
(`0c101a8c-6333-4f2f-a79c-b40bf548d65a`, `09413a4d-f693-485a-af8b-dea0f38179d0`) stopped during compilation. The final
runs above split the selection. Attempts interrupted before recording have no run ID.

Formatting, changelog, instructions, test delays, TODO and spec checks passed. The spec checker reported 367 warnings
and no errors.

I reused the full screenshot update at `e1b601fb` (`5a6f4e99-e28b-4afb-a95b-0e358fd6cd8f`). I inspected the six changed
images in both appearances. Later edits affected no text in those scenes. The rebase brought in plan records and the
records transport fix without changing any patch. I skipped unrelated suites and live agents because no launch behavior
changed.

### Review gate

Opus High reviewed each PR. Its findings led to more precise host and checkout advice, corrections for setup on restart
and updated test expectations. The four-part spec review found missing dependency declarations and comment issues. Two
rounds of focused review verified the corrections, including the local-only connection rule for spawn. Gemini 4 Neon
High raised eight wording points. I revised the text and checked it locally, keeping “encoded” because the first message
can count for more bytes than the original text.

### Landing

Codex (Farhelm) moved the agent's Restart into a separate function. We moved the new Grok remedy there and kept the
app's advice during goal inspection. We also corrected two comments about where spawn runs. The supervisor relays it to
the helm. The restart plan's new version check and identifier names still apply. We updated both themes for the tracking
settings after Codex joined the sidebar.

One older ambiguity came up in review. The manual says spawn refuses a template that requests a managed checkout. With
no host set in that template, an explicit working folder can override the checkout before the check. We left this for a
separate decision because changing precedence would affect existing commands and this plan covers guidance only.

We reviewed all six plans together against main. Independent readers checked every rebased plan in full. Three more
readers checked the corrections to the probe, Restart, command guidance and Trash. We verified the two relay comments
against the call path and checked the screenshot references locally.

We ran the Linux tests through `python3 scripts/record-test-run.py`. The first arm64 SSH worker build stopped before
tests because the Grok change removed a type the Codex probe needs and a new test still used the previous Restart
signature (`288ec250-72e9-40bb-95e4-ea5bc31e5b6b`). Review also caught a caller missing the new advice argument. After
those fixes, `cargo nextest run --locked --lib` passed all 7,947 selected CLI, protocol, supervisor, helm and GUI cases
with four slots and no retries (`97ed0a0a-1077-4e94-8f70-96ce890a5548`, `ab497acc`). Later changes outside Trash were
comments and reference images. All 88 Trash tests passed with the label fix on x86-64
(`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/trash::/)'`, `f0004900-9472-4929-84ec-e01bcc945d10`).

On x86-64, `python3 scripts/check-gui-goldens.py --update` captured 822 scenes (`cd320afb-239d-4978-b91a-9b20dd0800a6`,
`b457b398`). We reviewed and published 32 changed Settings pictures. The later alias correction only affects Trash when
an alias is present or two names would coincide. The captured fixtures don't have that collision.

`python3 -B scripts/spec-for check` passed each plan with 370 to 379 warnings. Rust formatting, shell syntax,
ShellCheck, instruction links, changelog format, TODOs and the test delay check passed. Repository-wide dprint flagged
six unchanged files. The changed Markdown passed separately. We skipped unrelated suites and hosted Mac reruns because
these landing edits didn't change the Mac process checks or installer. CI runs only on demand.

The additional x86-64 run passed all 252 selected process, report, probe and cleanup tests
(`cargo nextest run --locked -p farhelm-supervisor --lib`, `d699a2b3-28bd-4f92-99c8-6a79b84526b7`). Gemini 4 Neon High
found no wording issues in the landing corrections.
