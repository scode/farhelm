# Delete, Stop and other questions never give screen readers the sentence that says what will happen

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A screen reader user who is asked to confirm a destructive action hears the question's title, its buttons and any line
that quotes a host value (such as the session's title), but not the sentence that says what will happen (for example
that a session is still running and will be killed, that open terminal tabs close, or that a sandbox's files, sessions
and snapshots will be deleted). That sentence is on screen only.

## Details

Bucket: `high`. The warnings on destructive questions are missing for every screen reader user. It is not highest
because the title and the button still name the action and its target. If unheard consequences amount to missing consent
under R-MSEN9, it is.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-components-1/f1`, `gui-prompt-operations-1/f1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-R42A3's named gap for R-R6TZG covers approval cards and an agent's Add host request
only.

Location: `crates/gui/farhelm-gui/src/components/dialog.rs:453`

A question's summary and lines are `Line` values. A `Line::App` renders as a bare SharedString
(crates/gui/farhelm-gui/src/host_text.rs:1607-1614). GPUI's SharedString and &'static str elements have no id and define
no accessibility role (vendor/gpui/src/elements/text.rs, `impl Element for SharedString`); only a `Text` with an id, or
a container with a role and name, makes a node. The containers add none: DialogFrame draws its summary in a plain div
(components/dialog.rs, `if let Some(summary) = self.summary`), and the prompt draws its lines in plain divs in all three
presentations (crates/gui/farhelm-gui/src/prompt.rs: the anchored branch's
`Line::App(_) => div().flex_none().child(line)`, the centered body's `question.lines ... div().child(line)`, and
`inline`). The dialog node carries only the title as its name and no description. A failed attempt's reason
(prompt.rs:929 `reason`) is an `Option<Line>` drawn the same way, so a reason in the app's own words is not exposed
either (launcher/view/hook_question.rs:407 and :450), while a reason that quotes the helm is a sentence and is. By
contrast a HostSentence is a labelled node, and the frame's footer note sets a Label role and name, so lines with a host
value are exposed and lines in the app's own words are not. custom_flags.rs states the premise in a comment: plain text
is not in the accessibility tree. Route in shipped code: row menu Delete on a live session,
crates/gui/farhelm-gui/src/session_list/delete.rs `question` (`question.line(consequence(row))` and
`question.line(MANAGED_CHECKOUT)`, both strings); Stop, session_list/stop.rs `.line(consequence)`; Settings' sandbox
delete, settings/tensorlake_sandboxes.rs `.line("Its files, sessions and snapshots will be deleted.")`. Other string
callers: hosts/setup.rs:302 summary, trash/dialog.rs summary, session_list/restart.rs:426,
session_list/environment.rs:668. Why it is wrong: R-R6TZG (CONTRACT/keyboard-focus.md): "All consent, warning and status
text shown in the desktop app is exposed to assistive technology". How to verify: record driver nodes for a question
with a string summary and a string line; no node has either as its label or value. The existing test prompt_tests.rs
`a_summary_that_names_a_host_value_is_drawn_and_named_escaped` checks only that the string summary is painted, so it
passes with this defect. Fix: give `Line::App` a labelled node where a question or frame draws it (a role and name on
the wrapping div with an id per line, or gpui::Text with an id), and assert the node in that test. Do not change
`Line::label_element`, which is for text its control already announces. Basis: source reading only; no screen reader or
accessibility tree was run.

Reviewer's bucket suggestion: high. The consent text of the app's common destructive questions is missing for these
users. Uncertainty: this could be argued as highest, since a user could confirm a kill or deletion without hearing its
extent; I put it at high because the title and the button's name and help still say it deletes or stops the session.
Confidence: confirmed by source for the missing node. Possible cover: R-R42A3 lists known gaps for "some approval text",
naming approval cards and an agent's Add host request only; these questions are not in it.

Nothing else exposes these lines. DialogFrame's card has Role::Dialog and the title as its only label
(components/dialog.rs:692-696). The anchored and inline questions set only a role and the title (prompt.rs:1150-1151 and
:1300-1305). The layer wrapper sets an id but no role or name (layers.rs, `content` in `overlay`), and a scroll stop is
named by its short label only (dialog.rs:755). GPUI does not copy painted text into an ancestor's node:
`Interactivity::write_a11y_info` writes only properties set explicitly, plus a Label's own name as its value
(vendor/gpui/src/elements/div.rs:3710-3793).

Where the prompt draws the lines: anchored at prompt.rs:1135, centered at :1177, inline at :1317-1322, and a string
reason at :929-937. The repository states the premise itself at terminal/tunnels.rs:1055 ("A plain string paints the
words but gives GPUI no accessibility node, so a sentence gives each paragraph its own label") and
approvals/card.rs:422.

Shipped questions that pass strings: session_list/delete.rs:186 and :199 (agent and tabs consequence, managed checkout),
stop.rs:187, replace.rs:187, restart.rs:426, environment.rs:668, terminal/set.rs:745-746,
settings/tensorlake_sandboxes.rs:338, hosts/add.rs:648 (taking over a host: the other Farhelm loses access),
hosts/setup.rs:302 and the trash/dialog.rs summary. Reasons passed as strings: launcher/view/hook_question.rs `save()`
("Couldn't save the setting." and the busy line). Not affected, because they use sentences: the YOLO, hook setup,
tunnel, container delete, custom agent delete and host removal questions.

The confirming button's hover help is exposed as its description. For Stop and Restart that says the agent is stopped.
For Delete it is only "Delete this session and its state now", and it never gives the tab count, the uncertain-status
warning or the checkout line.

Test gap: `a_summary_that_names_a_host_value_is_drawn_and_named_escaped` checks a plain-string summary only as painted
text, and the refusal tests all pass a HostSentence as the reason. `assert_accessible_warning` in terminal/tunnels.rs
does the right check, for the tunnel warning alone. A prompt test should cover all three presentations. No reason, of
either kind, is announced as it arrives; that is separate.
