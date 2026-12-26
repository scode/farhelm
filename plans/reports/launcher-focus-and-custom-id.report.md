# Launcher focus and missing custom agents

## What this was about

Fixing a problem in Settings can make the button that opened Settings disappear. The next Enter could then launch a
session or start a paid snapshot build. As requested, New sandbox keeps **Open Settings → Recipes** visible and returns
focus there. Elsewhere the launcher uses **Cancel**. This works when a helm update arrives with Settings open, when
Settings closes and when the account read finishes later. Clicking without focusing the button or moving focus elsewhere
leaves focus where you put it.

**Restart with…** used to tell you a custom agent was gone without telling you which ID to use. It now names the ID and
carries it into **Add custom agent** from the launcher. An existing draft wins. Typing a display name keeps the supplied
ID. Leaving the suggestion untouched or clearing the whole form lets you close without discarding anything.

## Things you should know

- As requested, **Supports session resumption** stays unchecked. Its permanent, searchable help explains why sessions
  started on the Agent tab need it and sessions started on the Command tab use their own resume command. The latter can
  still open **Restart with…** when the agent is gone. The Agent tab's disabled menu item explains the problem.
- Deletion can race with a submitted restart. The helm now identifies that specific refusal so the launcher and session
  row can name the missing ID even when a refresh failed. A restored agent becomes usable again even if you switched
  sessions before the reply. The original error is still there when you return through the notice.
- Farhelm can reserve an ID after you saved a session. Add shows that ID but Save still refuses it. Plain **Restart**
  can use the saved launch when available. A malformed value from a host is shown escaped and leaves Add blank so
  removing a line break cannot turn it into a different ID.

## Open questions and possible follow-ups

No product decision is outstanding. The review found that after adding an agent the existing editor calls back into
Settings to change pages, despite the rule against child views updating their parents (R-0M22M). I left that alone. It
predates the change, and the new focus handover observes the editor independently. Changing navigation would be a
separate refactor.

## PRs

- [#6752](https://github.com/scode/farhelm/pull/6752/changes) Return focus to Recipes or Cancel when a Settings button
  disappears.
- [#6767](https://github.com/scode/farhelm/pull/6767/changes) Identify the missing custom agent and prefill Add.

## Checks run, reused and skipped

- Recorded Linux nextest runs with four slots and no retries covered launcher, Settings and session header behavior
  (`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::|settings::|session_pane::header/)'`). All 1,560
  passed on the first PR (aa657f5e-2760-4911-bf43-a344b28fce9c) and all 1,575 on the final tree
  (fc1f1ebc-459f-429e-930d-ddd130783275). No runtime skips. Early new focus tests assumed a redraw had not occurred or
  that Build was available. Corrected those fixtures and reran narrowly before the full selection.
- Reused 10 passing helm and protocol restart and marker tests (ef52204b-f025-4313-87f1-98c49aabf26d) and Clippy for
  those crates from 2d52500753a7. Only a comment changed there afterwards.
- Inspected and published 20 changed light and dark Settings references. Full `check-gui-goldens.py` comparisons passed
  on the first PR (7c2a386b-e39f-4e6a-b375-61a7c1264585) and at 4789c83f48b2 (e1b29599-34bf-4e57-bdb6-ef52b4491648).
  Reused the latter because the final wording affects deleted-agent **Restart with…** messages, which no reference scene
  draws. Interrupted attempts counted for nothing.
- GUI Clippy with warnings denied, all 120 GUI lint demonstrations, Rust formatting, spec checks, changelog format and
  the test sleep check passed. Skipped the full workspace and live harness suites. The changed paths use the desktop and
  helm, with no changes to supervisor execution or the custom agent CLI.

## Review gate

Opus High reviewed each PR. Both PRs were verified through follow-up spec reviews, including delta reviews. The
three-part whole-stack review was clean at 77513414ff96. Gemini 4 Neon High caught two wording issues. I clarified that
only **Restart with…** needs the agent registered again and used the actual **Restart** action name in the fallback.
Those changes, their test assertions and a helm comment were verified locally at ee76225ffacd.
