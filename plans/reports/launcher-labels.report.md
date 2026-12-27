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
