## What this was about

The session launcher could hide characters in a name, forget a choice you meant to save or show a warning about an
intermediate template instead of the settings you'd launch with. Applying a numbered template over a taken name could
also leave you stuck on the refusal.

## Things you should know

- New session names, conversation IDs and session file paths now spell out invisible and direction-changing characters.
  An untouched value retains its original bytes. As agreed during planning, typing `<U+200B>` enters that character. A
  conversation ID or session file path containing it is refused. A tab entered this way as the entire name reaches title
  validation instead of silently requesting a generated name.
- Save as template keeps Approvals checked when a chosen safe default survives an agent switch. This includes choices
  restored from Clone or a recent setup. A passive default stays unchecked. Switching agents still drops a built-in YOLO
  default.
- If the selected host now points to another installation, Save as template warns and refuses to save it with the old
  folder. Uncheck either field, or cancel, choose the host or folder again and reopen the panel. An open panel keeps the
  machine and folder it captured.
- A template reset to a riskier default now shows the red warning with Undo even without switching agents. Templates
  applied from Command use the approvals level the Agent tab kept. A template explicitly choosing the final level
  suppresses the warning. Undo restores the whole draft and discards pending folder listings and checkout previews.
- After several templates the notice explains the choices you lost, including a model or effort lost on a round trip. It
  leaves out an approval change already explained in red.
- Switching from exact `docs` to numbered base `docs` asks again and can advance to `docs-2`. Reapplying that base keeps
  its number for the same host and repository. A late refusal can't advance a new search just because the names match.

## Open questions and possible follow-ups

- A review found a pre-existing case where a batch that only switches hosts away and back before redraw can reuse a
  pending checkout preview. An old refusal could skip a name that has since become free. This plan covers changes to the
  name or its numbering policy. I left changes to host-only switches out because they affect preview behavior
  independently of naming.
- Searching for another agent by hand from Command can still switch Guarded to YOLO with only a plain notice and no red
  warning or Undo. A template sequence launched without the form can still lose effort or approvals without a notice.
  The plan explicitly leaves these two cases in the feedback queue because it covers applying templates in the open
  form.

## PRs

- [#6811](https://github.com/scode/farhelm/pull/6811/changes) shows hidden characters in names and conversation fields.
- [#6814](https://github.com/scode/farhelm/pull/6814/changes) keeps safe approval choices and refuses mismatched
  machines and folders.
- [#6817](https://github.com/scode/farhelm/pull/6817/changes) warns on riskier defaults and explains lost choices.
- [#6826](https://github.com/scode/farhelm/pull/6826/changes) restarts numbering when an exact name becomes a template
  base.

## Checks run, reused and skipped

- On Ubuntu 24.04 x86_64, recorded
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(launcher::) | test(templates::)'` with four slots and no
  retries. All 1,438 passed at `2692b203` (run `2c027cd0-3f46-4c45-8b3a-2344ca4519e0`). The launcher and template
  screenshot comparisons passed there too (`check-gui-goldens.py`, scenes `launcher-*` and `template-*`, run
  `86f21459-50d0-4e10-acb4-d8c8b7ccd448`). Reused for unchanged behavior after two notice edits. At `3e3d05c0`, all 76
  `templates::apply_tests::` tests passed (`e3ce4ead-a25b-483d-a209-9bea2111464a`) and the same screenshot comparisons
  passed again (`9e98c246-cb9c-4f6c-9815-271a32693bef`).
- Earlier save tests assumed the wrong request ordering and checked a stale frame after reopening. Retained runs
  `fc5b052f-0b40-4e72-b9b0-9343d4f418a3` and `061a1b99-79c9-43ec-be24-e451fe02ad6e`. Corrected the fixtures and verified
  the focused case (`d753c3d6-3daa-4b3a-bfe9-e9b92b812deb`) and 160 related tests
  (`346d91f6-00a2-41d1-9ff8-5524f006e508`).
- Checked the diff, Rust and Markdown formatting, spec structure, agent instructions, changelog format and test delays.
  No errors. The spec and instruction checks still report unrelated warnings.
- Skipped the full workspace, live-agent and native macOS runs. These changes concern desktop form logic and rendering.
  The focused Linux checks don't establish native Mac behavior.

## Review gate

Opus at high effort reviewed each PR. I addressed the findings, including how a stale save refusal clears and which
template changes the launcher explains. The individual spec reviews led to local wording corrections and follow-up
reviews of the notice and numbering fixes. Three reviewers checked the full stack. Their two findings about
whitespace-only titles and pending Browse replies were fixed in the owning PRs and verified by a two-part delta review.
Gemini 4 Neon at high effort reviewed the in-app wording. I applied both suggestions to the notices and verified the
text changes locally.
