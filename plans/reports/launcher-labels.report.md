## What this was about

Several controls used a different name in help or when read aloud. Others left out a step needed to launch or restart a
session. All nine examples still applied. The changes stay within the small wording fixes you chose.

## Things you should know

- `restart-button-announced-as-resume.md` — The session header and recovery card now announce Restart by its visible
  name. The help still explains whether the conversation resumes and warns about background jobs.
- `new-template-told-to-click-bolt.md` — The editor now says to save before clicking ⚡ when a template is new,
  duplicated or only eligible after an unsaved edit. A saved template you can already mark still points to the bolt.
- `template-list-has-three-names.md` — The shortcut list and Close help now call the Cmd+J dialog the template launcher.
  Templates is still where you edit templates.
- `switcher-field-says-name-starts-session.md` — New in the quick switcher now says the text supplies a name. Opening
  the session launcher still starts nothing.
- `permission-help-names-wrong-docs-section.md` — The shared help names “Permission modes”, the heading at the existing
  link. This also fixes the reference in the session list.
- `command-agent-without-resume-unwarned.md` — The Command tab explains that choosing an agent alone won't enable
  Restart. You need Resume, a resume command and enough information for Farhelm to find the conversation.
- `deleted-custom-agent-refusal-lacks-remedy.md` — The Agent tab now gives the same advice as the disabled button when a
  saved agent was deleted. A click on a just-deleted agent button also suggests another agent. Command and Restart with
  keep their own remedies.
- `launcher-mixes-harness-and-agent.md` — Model hints, search results and accessible names now say “agent”. The
  `harness:` search still works.
- `yolo-stop-asking-hides-the-undo.md` — The permanent answer says how to turn confirmations back on in that host's
  settings. The choices and defaults are unchanged.

## Open questions and possible follow-ups

I recommend stopping here for this group. The fixes use the controls' existing help and labels. I found no other report
fully resolved by them and no reason to change a shared control. Announcing status changes in the template editor is a
separate accessibility question (`template-editor-status-lines-silent.md`) beyond this wording pass. The Antigravity
guide still calls the model placeholder “Harness default”. Update it at the next docs refresh. This plan excluded
website edits.

If a highlighted custom agent disappears before Enter, search still says it is no longer registered. The general search
rule calls for a generic warning instead. I left that separate case alone because the requested fix covers a saved
launch choice and Restart with can lock the agent, making “choose another agent” impossible there.

## The PRs

- [Clarify launcher and template controls](https://github.com/scode/farhelm/pull/7006/changes)

## Checks run, reused and skipped

- On Linux, recorded `cargo nextest run --locked -p farhelm-gui --lib` filtered to the affected launcher, template,
  shortcut, switcher, permission and session controls. All 855 selected tests passed
  (`5d89b14f-6350-4dc1-802d-d86b359a887e`). The local connection ended early. I retrieved the completed run's summary
  and output from the worker and verified the exit status and test count. The 132 search tests passed after spec review
  (`40721188-960c-4bf1-b9ba-7f850bf71743`). All 855 passed again after the wording review
  (`d90d465a-6cb0-49a2-ac9f-fe98c473916b`, `bc9be924`). Only line wrapping changed after that.
- Recorded `check-gui-goldens.py --update` twice, before and after code review (`cb121f4d-63d9-4ddd-b085-5b40bcb59755`,
  `d8a9e4c9-776a-4656-9fa6-9c58c9bf355c`). One intervening attempt stopped before the renderer started. Both complete
  runs produced identical sets of 822 pictures. I inspected the 62 changed pictures and published the new references.
  The launcher, shortcut and tooltip comparison passed at `3407f30b` (`43d21598-f7a6-443e-b771-0b353c15248e`).
- Formatting, whitespace, changelog, instruction, test-delay, TODO and spec checks passed. The spec checker reported 376
  warnings and no errors.
- Reused that comparison because the later search misses, withdrawn choice and two hover messages do not appear in those
  scenes. Skipped unrelated workspace tests because dispatch, storage, permissions and restart behavior are unchanged.

## Review gate

Opus found a stale permission-help assertion. I fixed it, corrected the Restart test description, covered a saved
template with unsaved edits, clarified stale picks and the optional agent choice, and revised the changelog fragment.
Both parts of the whole-stack spec review completed at `3407f30b`. Reviewed, then corrected locally. Search now mentions
shells on a miss and keeps the existing diagnostic for a vanished search result. The final wording review led to two
changes. Resume no longer assumes every agent uses a conversation ID, and the YOLO hint names Permissions in the host's
settings.

### Landing

The two-part review found that the instruction to save before marking a template for quick launch was visible only on
screen. Screen readers now get the same instruction. We kept the Codex plan's experimental badge with the new labels and
updated the screenshots for both themes. The sandbox guidance uses the same host choices without changing their meaning.

The executor left one item for the separate docs refresh. It should update “Harness default” in the Antigravity guide.
The new label is “Agent default”. The guide stays with that refresh because ordinary plans leave those pages to the docs
reviewers.

Independent readers checked the three plans together and reviewed each rebased plan in full. Two further reviews covered
the corrections. We checked the final disk wording and the test’s empty-editor assertion against the review findings.
The wording review covered the new help and refusals. We kept the separate approval warning on both permissions and the
distinction between a preparation limit and a host's actual disk.

The SSH test worker used Linux on arm64 and the screenshot workers used Linux on x86-64. Checks ran through
`python3 scripts/record-test-run.py`. The first `cargo nextest run --locked` selection covered Codex, restart, launch,
permissions, templates, environments and related integration tests. Of 7,442 tests, eight failed
(`b32b3840-5980-473a-8d21-7241248f1bd6`). The login-shell check returned early because zsh was absent. A second worker
reproduced the seven template failures (`33d5ec83-1634-4318-b191-82665c367c10`). We focused the intended agent directly,
scrolled Save into view and limited the hook timing test to agents that use terminal hooks.

The narrower run cleared four failures and reproduced the four Save cases (`fae6bef0-bd95-49d6-bd91-f1be2c3fa38f`). A
further build stopped on a borrow error before tests (`f8126927-85d3-4ac1-b14f-fd3aa9deebf4`). After moving the
recording guard past the last use of the connection, all six focused checks passed
(`6ecb4b87-bc1f-4232-944b-2fb7121262d5`).

We reviewed the light and dark captures from `python3 scripts/check-gui-goldens.py --update` for Codex
(`ae6fcd32-aed9-4a86-8b45-714d6189d061`) and the combined launcher (`0ef1abe2-8fb0-42be-b5e5-74f1f06bd65f`). They cover
the overlapping settings and launcher scenes. Later changes to recording eligibility and command help don't change these
scenes.

Formatting, instruction, changelog, TODO and test-delay checks passed. `python3 -B scripts/spec-for check` reported no
errors and 376 warnings. We skipped unrelated workspace suites, release checks and live vendor sessions. The changed
paths had focused coverage and real agent runs require a separate request. CI runs only on demand.

A separate `cargo nextest run --locked --lib` selection covering the helm, supervisor and protocol passed 1,461 of 1,462
cases (`6aa96498-9c82-48d8-9e68-b714cc470df9`). We preserved “above the” in the disk message so the test still
recognizes the refusal. After the client disconnected we found the completed x86-64 GUI and supervisor run in the saved
output. All 5,688 selected tests passed at `39a0db71` (`cargo nextest run --locked --lib`,
`dd1b1b1c-a06c-48b5-b4d5-1851a246e921`). The final arm64 run below covers the later edits.

The final arm64 run passed all 6,005 selected GUI, supervisor and helm tests, including the disk limit and empty draft
regressions (`cargo nextest run --locked --lib`, four slots, `6454c3eb-17a2-4061-ba0e-dbb52163eae6`). We retrieved the
result by invocation after the local client disconnected. The two screenshot runs used the same picker and settings
layout as the merged code. We reused those captures from `d28a483f` and `6debccf0` and verified the combined reference
list after folding them into their respective PRs.
