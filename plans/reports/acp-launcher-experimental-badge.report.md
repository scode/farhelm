### What this was about

The TODO entry said nothing in the session launcher showed that Antigravity (ACP) is experimental when you choose it.
Before this plan, the only signs were the words "· experimental" trailing its chip's name, which read as part of the
name, and a quiet note under the Initial prompt that most people never scrolled to. You could also choose it again from
search, a recent setup, a template or Restart with without seeing either sign. At planning you approved:

- an amber Experimental badge inside the Antigravity (ACP) chip, after its name, with an amber edge on the chip while it
  is not chosen;
- an amber warning callout right under the agent chips while an experimental agent is chosen;
- new wording for the rule on how directly integrated agents are marked (R-X7A0R): "an amber Experimental badge wherever
  the harness appears" in the launcher, with open sessions kept quiet. The places you approved were the chips, wide and
  narrow search results (model rows included), recent setups and Restart with's held agent;
- new wording for the rule on the launcher's warning colors (R-QXVGM), so that experimental badges and callouts use the
  warning color, and red stays reserved for permission danger.

The first PR added the badge to the agent chips. The second put the same badge on every other place in the launcher
where you choose the agent:

- search results, wide and narrow: the agent type, its models from the catalog and from past launches, and templates
  that choose it;
- the model list's rows that name it;
- recent setups, both in the start column and in search;
- the agent Restart with holds.

Each badged place also says "Experimental" to screen readers, and its hover help explains what the badge means. The
callout replaces the old note under the prompt. It shows in New, Clone, Replace with and Restart with whenever an
experimental agent is chosen. It says the integration is early, not yet expected to give a good experience and may
change or break between releases, and recommends a terminal-mode agent for everyday work. Both rules carry the wording
you approved, and the spec's change log records that this replaces the 2026-12-08 decision to keep the marking quiet.
The Start a session and Antigravity docs pages describe the badge and the callout. The TODO entry is removed, and the
Antigravity (ACP) changelog fragment covers the new marking.

### Things you should know

- **Templates and the model list are marked too.** The places you approved did not include templates or the model list's
  rows (only model rows in search). The spec review pointed out that a template choosing Antigravity (ACP) would be an
  unmarked way to choose it, against "wherever the harness appears", so templates get the badge in the start column and
  in `tl:` results; the model list's rows get it for the same reason. The template editor is untouched, as you decided.
- **A badge does not sit beside an agent name the row cut off** (with one exception, long model IDs, under "Open
  questions and possible follow-ups"). In the wide layout, when the search pane is narrow, an experimental result's
  badge moves under its words rather than squeezing the agent's name to an ellipsis. In narrow search, a recent setup of
  an experimental agent now takes three lines: the agent and badge, then the folder and host, then the settings. Because
  the folder has a line of its own, two setups whose folders differ only in the final folder name still look different.
- **The hover sentence is now "This agent integration is experimental: …".** Before, it said "It is experimental", which
  read oddly after a sentence about a model or a template. For recent setups and templates the sentence comes before
  their summary, so a long folder or wrapper cannot push it out of the tooltip.
- **One small change outside the badge.** In search results, a highlighted recent setup that cannot be used now draws
  its text in the highlighted row's colors, as the start column already did. Without that, the badge and words would not
  read against the highlight.
- **Screenshot tests.** The first PR changes 36 of the GUI's reference pictures, because the Antigravity (ACP) chip, now
  badged, appears in almost every launcher scene. The second PR adds two scenes, wide and narrow, with Antigravity (ACP)
  chosen: its badged recent setup, its search results and the callout.

### Open questions and possible follow-ups

- **Text about the agent once it is chosen carries no badge: confirm or ask for it.** Several things name the chosen
  agent: the Initial prompt's placeholder and note, the model field's hint, More options, the YOLO question and the
  Launch button's screen-reader name. The code review asked for them to be badged too, since your approved wording says
  "wherever the harness appears". I decided against it: the chip's badge and the callout are already on screen right
  beside them, and the places you listed at planning are all places where you choose the agent. The rule's detail now
  says this explicitly. The options are to leave it (my recommendation) or to badge those texts in a follow-up.
- **The warning-color rule could name the selected look.** The warning-color rule (R-QXVGM) now says experimental badges
  "use yellow warning colors". That yellow is the same warning color the rest of this report calls amber. On a selected
  chip or row, though, the badge takes the selection's inverted colors instead, as the plan specified and as everything
  else on a selected chip or row does. Nothing is wrong on screen. If you want the rule exact, the amendment would add
  "except on a selected chip or row, which inverts them". I recommend leaving it: the rule's intent, warning rather than
  danger colors, holds.
- **The change log lists fewer badged places than the rule.** The spec's dated change-log entry for this plan names the
  chips, search results, recent setups and Restart with, but not model list rows and template results, which the rule
  itself includes. The rule governs, so nothing behaves differently. I recommend adding the two places in the next
  spec-wording cleanup.
- **Long model IDs on model rows.** On a model row of an experimental agent, a long model ID can still shorten the
  agent's name in the middle while the badge stays whole. This affects the wide search pane, narrow search and the model
  list. The row's screen-reader name and hover help still carry the whole name, and the catalog's model IDs are short,
  so I left it. A follow-up could give the model ID its own truncation so that the agent's name and badge always stay
  together.
- **Tooltip rules' wording, found by the spec review, no user-visible effect.** Two of the rules on tooltip size
  (R-VVCRW, R-GQFTN) say "no clamp" in their summaries where their details mean "no limit on the number of lines", and
  the rule that tooltips never grow past the window's height (R-AVV1M) says so only in its detail. Recommended: fix the
  wording in the next spec cleanup; nothing needs to change in the app.

### PRs

- #5276 feat: badge experimental agents' launcher chips in amber
- #5278 feat: mark experimental agents everywhere in the launcher

### Checks

Run now, on the stack's tip:

- The launcher's GUI tests,
  `python3 scripts/record-test-run.py ... -- cargo nextest run -p farhelm-gui --lib -E 'test(/launcher::/)'`: 639 of 639
  passed (run e8eb7aa5-628e-4421-95aa-fc79b47e10c7).
- The GUI screenshot goldens, `python3 scripts/check-gui-goldens.py --update` (every scene, through the recorder): only
  the new experimental scenes changed (run 768d90cf-e23f-44e7-a741-aa796a8aef37), and every changed picture was
  inspected. The pictures were then published with `python3 scripts/gui-goldens.py publish`, which stores them in the
  private reference store and records them in the manifest each PR carries. No separate comparison run followed; the
  update run is the evidence.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` passed, the code is formatted with `cargo fmt --all`, and
  `python -B scripts/check-test-sleeps.py` found 0 unannotated delays.
- `python3 -B scripts/spec-for check` reported 0 errors, and `python3 releasing/check-changelog.py format` passed.
  `dprint check` flags only `TRIAGE_OUTCOMES_ARCHIVE.md`, and `python3 scripts/check-agents-md.py` reports 8 errors and
  1 warning in review-feedback citations; both are already so on main and untouched here.
- Two deliberate breakages confirmed that the new layout tests catch the bugs they guard: the badge squeezing the agent
  name in the wide pane (run a58014cb-afab-490b-a834-68184adb8ed9), and the folder sharing the agent's line in narrow
  search (run 3bd91c0f-8772-452b-a1c1-faca6c56035d).
- Retained failures, each a fault in a test I was writing and fixed in the same session:
  da919056-16b3-4c05-94c7-6a9b44993d38, 1656167d-f4c2-44d4-ace1-530f7001abac, fc5d520e-a5f6-4a77-a4e5-720eabffb71a,
  d73f8f04-938f-4c99-9434-2111d905c67e.

Reused:

- The component tests,
  `python3 scripts/record-test-run.py ... -- cargo nextest run -p farhelm-gui --lib -E 'test(/components::tests::radio_group::/)'`:
  15 of 15 passed on the first PR's head (run 1af91df3-1cbe-4980-8e2f-22188bef0a47). The second PR changes no component
  code, so that run still covers the tip.
- The first PR's full golden update (run d83f2d03-4acb-47d8-9352-b910198ccdbf), where 36 scenes changed, all from the
  chip's badge. The tip's full update above re-rendered every scene since.

Skipped:

- **The workspace test run.** The change is limited to drawing in the GUI's launcher and one GUI component, which the
  launcher and component suites cover.
- **The GUI end-to-end smoke.** None of its steps chooses or looks for an experimental agent, so nothing it drives
  changed, and the launcher suite covers the new drawing.
- **The website build.** The two docs pages changed only in prose, with no front matter, links or anchors touched.

### Review gate

Each PR had an independent code review (gpt-6.2-sol, high effort):

- **First PR:** one round with three findings, all fixed. The golden manifest was missing from the PR. Screen readers
  did not hear "Experimental" as part of the chip's name. A test of a check that exists only in debug builds also ran in
  release builds.
- **Second PR:** five rounds; the fifth found nothing. The earlier rounds found that model list rows and template rows
  were unbadged, that hover help on model rows and on recent setups that cannot be used did not explain the badge, that
  the badge did not read on a highlighted row of a recent setup that cannot be used, that the new marking had no golden
  scenes and too few tests, that the agent's name was cut to an ellipsis beside the badge in both layouts, that the
  explanation could be pushed out of a long tooltip and was worded ambiguously, and that in narrow search sibling
  folders looked alike. All of those were fixed. Two findings were not fixed in code: badging text about an already
  chosen agent, and long model IDs; both are under "Open questions and possible follow-ups" above.

Both rule edits are in the second PR; the first PR edits no spec file. The spec-compliance review ran on the second PR
after each round of changes. Its findings were template rows left unmarked and missing obligations in the
experimental-marking rule's detail; both were fixed, and its later rounds were clean. On the whole stack it came back
clean: both rule edits match the wording you approved word for word, and nothing in the code, module specs or docs still
assumes the old quiet marking. Its notes for the record, the warning-color wording, the change log's shorter list and
the tooltip rules' wording, are the second, third and fifth items under "Open questions and possible follow-ups".

### Landing

#### What landed with it

This was the only plan in the round. Since its PRs were based, main gained acp-shift-click-tunnel (#5277), which touches
transcript links, not the launcher. The rebase conflicted only in bookkeeping: `TODO.md`, where both sides removed an
entry and both removals were kept, and the dated change log `spec-lore/HISTORY.md`, where both entries were kept, main's
first.

#### Review

I read the whole change against the plan. It does what the report says: an amber "Experimental" badge on the
experimental agent's chip and on every launcher row that names it (search results, recent setups, templates, a held
agent), a warning callout under the agent choices while it is selected, and "Experimental" in each badged place's
screen-reader name, all keyed off the one per-harness experimental flag rather than a check on a named agent. The two
product rule edits (R-X7A0R, R-QXVGM) carry the wording you approved at planning.

Two spec-compliance reviewers, one per part of the routed rules, checked the rebased change. Both were clean. Their
record-only notes: R-QXVGM's new wording doesn't mention that a selected chip's badge takes the selection's inverted
colors; R-X7A0R's summary doesn't point to the detail exempting text that names an agent already chosen; the dated
change-log entry lists fewer badged places than the rule, matching what was approved at planning; and the new-container
dialog still says "· experimental" in words rather than wearing the badge, which no rule requires.

#### Possible follow-ups

The report's open questions and follow-ups stand; the first two match the reviewers' notes above.

#### Checks

The change is in the desktop GUI only, plus spec files, docs pages, golden manifests and bookkeeping. Main after the
merge is the tested tree plus plan bookkeeping; there was no landing fix.

Run now, on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- the desktop GUI crate's tests through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop` with
  `-E 'package(farhelm-gui)'`), which include the launcher's and the badge component's tests: run 7d413bf4, 3785 passed,
  4 skipped, no runtime skips;
- `cargo clippy --all-targets`: only the unused `save_ntfy_config` warning in the helm that main already has;
- the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`): passed.

Run now, locally:

- the GPUI screenshot goldens comparison (`python3 scripts/check-gui-goldens.py` through the recorder), since the change
  alters launcher scenes: run 4ae3c738-a05a-4640-821f-68e1272b9614, all four jobs passed. I also looked at two of the
  new launcher pictures (wide dark and narrow light); the badges and the callout look as the report describes;
- `python3 -B scripts/spec-for check`: 0 errors;
- `dprint check` on every Markdown, MDX, JSON and TOML file the change touches (the changelog fragment is excluded from
  dprint): passed;
- `python3 releasing/check-changelog.py format`, `cargo fmt --all -- --check` and the test-sleep check
  (`python -B scripts/check-test-sleeps.py`): passed;
- `python3 scripts/check-agents-md.py`: the same 8 errors and 1 warning main has, in files this change does not touch.

Skipped: the workspace runtime and end-to-end suites, the desktop app's checks and the GPUI end-to-end smoke. Nothing in
the helm, the supervisor or the desktop app changed, and the smoke does not look at launcher badges.
