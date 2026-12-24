# A marked template missing its agent or command still says the shortcut starts a session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user marks a template for quick launch and later removes its agent or command. The lit bolt's help still says the
shortcut starts the template right away, and the editor says it starts a session. Pressing the shortcut opens New and
asks for more choices instead.

## Details

Bucket: `other`. Misleading text; nothing is launched wrongly, and New explains what is missing.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-5/l8`, `gui-templates-3/l6`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `trailing-template-shortcut-help-drops-uniqueness.md` is about the same two help texts but
other gaps: missing uniqueness wording, and the hint for an unmarked template that cannot be marked. It does not cover a
marked template that is incomplete. `R-MMHY4` and `R-4FH5Z` state what the text should reflect. The fixes touch the same
functions.

Location: `crates/gui/farhelm-gui/src/templates/shortcuts.rs:198`

bolt_help (shortcuts.rs:196-223) uses its 'Can't mark' text only when the template is not marked. With marked=true,
eligible=false and no retired-agent refusal, 'behavior' falls to the None arm and promises an immediate launch;
'eligible' is not read again. dialog.rs:885-895 passes exactly that state, because eligible is may_mark(template) and
the refusal comes only from a retired agent type. A lit bolt stays enabled there so it can be cleared. The editor's
quick_state (editor.rs:1204-1212) has the same gap: its first arm covers only a retired agent, and its second says the
chord starts a session for any other marked template. R-4FH5Z: 'An edited marked template that does not supply what its
active launch kind needs opens New with it applied'; dispatch_tests.rs
an_incomplete_mark_opens_new_with_its_choices_and_banner pins that. R-MMHY4 says the bolt's hover explains launching and
the current choice.

Route: mark a complete template, open it in Templates, remove Agent type, save. A save does not clear the mark (R-4FH5Z
describes this state).

Test gap: hover_help_names_the_behavior_and_the_choice checks bolt_help for (true, true), (false, false) and (false,
true) with no refusal, and retired_agent_help_... covers marked and ineligible only with a refusal. (true, false, None)
is never checked.

Fix: when marked and not eligible, say the shortcut opens the launcher with this template applied, as key_help does;
give quick_state the same arm.

Confidence: confirmed from source, not run.

More on the editor's line: `quick_launch_eligible` (`farhelm-proto/src/launcher.rs:428-473`) is consulted only in the
later, unmarked arms (`editor.rs:1216`), so an unmarked template with the same content is correctly told it can't be
used for quick launch yet. It is false for a saved agent template with no agent, a custom agent without a registration,
or a command template without a command. The helm deliberately has no eligibility gate on the mark
(`farhelm-helm/src/preferences.rs:200-203`), and `R-W7W3F` also speaks of "A marked template that does not qualify". In
the marked arm, judge `quick_launch_eligible(&self.baseline.fields)`. The test
`the_quick_launch_line_says_whether_the_template_holds_the_mark` (`editor_tests.rs:2273`) covers only a complete marked
template; add this case.

Related queue item: `trailing-template-shortcut-help-drops-uniqueness.md` asks for other changes to the same help texts.
