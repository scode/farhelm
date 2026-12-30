# History: crates/gui/farhelm-gui/src/templates

Read before changing or removing a cited rule; nothing here is a current rule.

## Ported from the old app

- undated (R-BSNBS): the Cmd+J list's refusal while a launcher is prepared out of sight matches the old key listener's
  "preparing" context; the refusal during a host change in flight is new (the old list opened then and refused only the
  pick); source: I0859.12
- undated (R-QR5S8, R-REJTJ): a refused batch's alert sits where the old launcher said why a template did not apply; the
  six-second expiry for every origin's banner is also the old launcher's behavior; source: I0860.4, I0862.5
- undated (R-9356G): a quick launch returning the sidebar from Hosts to Sessions copies the old app, which did it
  through the list's New; source: I0859.10
- undated (R-RTA1T, R-XEKMZ, R-6BFEX): the refusal words for a failed template read, for a switcher pick and for a
  destination that is not `owner/repo` are the old app's; source: I0857.9, I0859.7, I0875.6

## Sequence pill

- undated (R-NHPWW, R-SG8P5): the old app's pill came in with a 200 ms fade and scale (`launch-sequence-enter`) and used
  the old stylesheet's amber tokens; the frozen implementation spec said the GPUI pill drew no entrance, while the code
  at the freeze already faded it in without the scale; source: I0861.7, I0861.9

## Dispatch

- undated (R-GZH60): the pilot dropped I0857.18 as mechanism stated in dispatch.rs; the pilot review reinstated the
  save-before-launch ordering as a rule because a queue refactor could keep the no-snapshot mechanism and still break
  the ordering; source: I0857.18

## Decisions

- 2026-12-28 (R-Y3VFW): the maintainer chose to keep a deleted template's draft as a new template. Checking only at Save
  let a rename remove a replacement created under the same name and move its shortcuts. Source:
  `trailing-save-remove-newly-recreated-template.md`.

- 2026-12-27 (R-4XYRN, R-AFV1Z, R-N3XR3) Comparing only the two ends of a direct sequence missed choices made by earlier
  templates because the starting draft has no agent. In plan `surface-sequence-choice-loss` the maintainer confirmed
  comparing the final automatic mode with every earlier effective agent permission (R-5RZZ4) and opening New before
  submission on escalation. Undo still goes back to the start. The TODO also required showing surviving losses even when
  the launcher never appears.

- 2026-12-26 (R-RQRZR) The maintainer chose to keep typing inside a template sequence after an unexpected key. A keypad
  digit or arrow could otherwise send the next Enter to an agent waiting for permission. See the triage outcome for
  `stray-key-hands-sequence-to-agent.md` in #6855.

- 2026-12-26 (R-QC80N, R-66PF9): The maintainer chose to keep typing inside a refused template shortcut through Enter or
  Escape. A name and Enter meant for a new session could answer the current agent's permission request. See
  `refused-sequence-typing-reaches-agent.md` in the triage archive.

- 2026-12-26 (R-Y3VFW, R-TY8RF): the editor sends a rename as one helm operation. Until then it saved, moved the
  shortcuts and deleted in separate writes, and remembered the name a stopped rename had stored so that Save could
  finish it. That could strand a duplicate when the editor closed or saved under a third name. Source: the maintainer's
  TODO entry from plan `templates-apply-what-they-show`, plan `atomic-template-rename`.

- 2026-12-24 (R-TZDNA): the rule said that a hook-setup answer made on a frame without the last applied template "does
  nothing". The answer launches nothing, but it is no longer always silent: R-5BEXS says when the launcher gives a
  reason and when the question just stays. Source: triage outcome `launch-without-setup-does-nothing-silently.md`, plan
  `launcher-finds-agents-and-models`.
- 2026-12-08 (R-SG8P5): decided that the sequence pill keeps its place centered on the main pane, 9 pixels lower in the
  Mac window while a session is open, settling the open question between P0132.12 and I0861.7; source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-NHPWW): decided that the sequence pill fades in at full size without scaling, settling the open question
  between P0132.12 (fade and scale) and I0172.2, I0861.9; source: resolved on the maintainer's behalf 2026-12-08, at
  their request, as a question needing no product judgment
- 2026-12-08 (R-NX9XK): decided that the sequence pill's candidates follow the live template list in the store, settling
  the open question between P0132.13 (a catalog read when the prefix starts) and I0861.8; source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-VYHXV): decided that focus goes to the launcher's search when a batch's edits remove the focused
  control, settling the open question between P0130.4 and I0860.5; the code still hands it to the closest remaining
  launcher control; source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no
  product judgment
- 2026-12-13 (R-1AB5B, R-W310D, R-DK175): the maintainer approved that Keep editing or Escape on the leave question
  returns focus to the control that held it before the question opened when that control is inside the editor (Model or
  Command after Escape or a macOS click, say), and to the Name field only when focus was outside it; until then it
  always went to the Name field; source: the maintainer's planning answers of 2026-12-13 for the
  `settings-dialogs-and-focus` plan (triage outcome `trailing-focus-return-change-loose-ends.md`).
- 2026-12-13 (R-1AB5B, R-W310D, R-DK175): on macOS a press on any of the dialog's buttons focuses nothing and falls
  through to the dialog, which takes focus itself (it is not one of the dialogs R-K8WN2 lists), so for a macOS click the
  question judges "before the question opened" by where focus was as the press began, as R-1AB5B's approved example (a
  macOS click from Model or Command) requires; judging by the focus the question finds would have sent every Mac click
  to the Name field; source: the executor of the `settings-dialogs-and-focus` plan, keeping the approved wording.
- 2026-12-24 (R-BSNBS, R-QC80N): of the forms waiting for the user, only a New form still holds back the Cmd+J list and
  quick launches. Until then any did. It follows from the maintainer's decision of the same date that New no longer
  brings back another action's form (R-G2CDR): a dismissed "Replace with…" form would otherwise have blocked quick
  launches with nothing on screen to say why; source: triage outcome `replace-with-opens-other-sessions-launch.md`,
  worked out by plan `menus-act-on-what-you-chose`.
- 2026-12-24 (R-72V1B, R-6BFEX): the maintainer decided that the template editor refuses to save what can never work. A
  model on an agent type without a model choice was saved before, and a test pinned it; a repository that does not parse
  was refused only on application. Source: triage outcomes `template-editor-saves-model-grok-build-refuses.md` and
  `template-editor-saves-invalid-repository.md`.
- 2026-12-24 (R-4XYRN): the maintainer decided that templates applied together are judged for the permission banner also
  when they end on the agent they began with, and also when an earlier one of them chose the more dangerous permission
  itself; source: triage outcome `stacked-templates-raise-permission-unwarned.md` and the maintainer's answer while it
  was planned.
- 2026-12-26 (R-4XYRN): the maintainer confirmed that a template resetting permissions to a riskier default must warn
  even on the same agent. A batch compares against the Agent choices kept when the user switched to Command. Source:
  plan `launcher-and-template-form-polish`.
- 2026-12-24 (R-S2VJ4, R-6TN6J, R-NX9XK): a template name completed with Tab matches only exactly at Enter and is
  refused when it is gone. Until then it was matched again like a typed word, on purpose, so it could start a
  longer-named template; source: triage outcome `completed-name-launches-longer-named-template.md`.
- 2026-12-24 (R-TZDNA, R-NBMCM, R-B589R): a template waiting for the launcher's catalog is no longer dropped by Launch
  or by opening Save as template; both are refused with a reason while one waits. Until then the session started on the
  form as it stood, with nothing said about the lost template. It follows from the maintainer's decision of the same
  date that the last choice wins (R-4VP47); source: triage outcome `waiting-template-dropped-by-launch.md`, worked out
  by plan `launch-answers-tell-the-truth`.
- 2026-12-24 (R-TZDNA): the user's own edit drops every batch waiting for the catalog, where the batches used to be
  applied over it. All of them go, since later templates build on earlier ones. Holding the form's fields until the
  catalog answered was rejected, because it would take focus and typed text away from the user. It follows from the same
  decision (R-4VP47); source: triage outcome `waiting-template-overwrites-later-choices.md`, worked out by plan
  `launch-answers-tell-the-truth`.
- 2026-12-24 (R-TZDNA): a launch press counts only from a frame that showed the last applied batch, in New and Clone as
  already in Replace with and Restart with. For this one case it narrows R-5NHH8 (2026-10-10), which lets an action
  taken before the screen updates act: a template can change the folder, the agent and the permissions of a real launch.
  It follows from the maintainer's decision of the same date on ignoring stray input; source: triage outcome
  `launch-sends-template-applied-after-frame.md`, worked out by plan `launch-answers-tell-the-truth`.
- 2026-12-24 (R-QC80N, R-BSNBS, R-66PF9, R-SETXJ, R-NBMCM): a template press, sequence prefix, switcher pick or Cmd+J
  that only a waiting New form holds back now brings that form back and applies no template. Until then it did nothing,
  also after the form's notice was dismissed. It follows from the maintainer's decision of the same date that whatever
  was dropped or refused is reported where the user acted (R-G2CDR); source: triage outcome
  `dismissed-launch-notice-blocks-quick-launch.md`, worked out by plan `launch-answers-tell-the-truth`.
- 2026-12-26 (R-72V1B, R-6BFEX): the `template-validation-and-stacking` plan kept the free-text model box for custom
  IDs. The editor and Save as template now check that text and the folder with the shared value check. The app still
  checks a GitHub destination separately, using the same parser as when it applies the template.
- 2026-12-26 (R-P14BV): replaying a template's own YOLO answer as a hand edit could undo the shared fold's decision,
  including in Restart with. Replay now takes the answer from the fold, even when it leaves the question open. Source is
  the `template-validation-and-stacking` plan.

- 2026-12-29 (R-1AB5B, R-K8WN2): Templates now keeps focus on a macOS button press. The departure question can use the
  focused control directly without recovering focus from the start of the press. Source is the
  `template-editor-and-shortcut-polish` plan.

## Retired old-app rules

- 2026-12-13 (R-BH250, R-AH1B8): retired two rules that described the old app. R-BH250 had the launcher reread templates
  when it opened and whenever the Templates dialog closed; the desktop app reads the pushed templates from the store
  instead, for its direct shortcuts (R-8WRYM) and for the launcher's `tl:` list alike. R-AH1B8 was the old app's
  accepted gap for a template Delete with no usable reply, which reported that deletion may have happened; the desktop
  app has no such reply path, since a broken channel resets the whole window (R-B403W, R-SWM7Z); source: triage outcome
  `trailing-spec-text-gui-modules.md`, carried by the `spec-text-accuracy` plan.

retired: R-BH250

retired: R-AH1B8
