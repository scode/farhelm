# A long session title squeezes the sandbox Delete warning to a few visible lines

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Deleting a session that lives in a sandbox or container asks a question beside the row or header button. If the
session's title is long, the warning itself is cut to a line or two and has to be scrolled, so the part saying that the
whole sandbox, its files, unpushed changes and other sessions are permanently deleted can be off screen while the Delete
button is in full view and, while the sandbox is connected, already focused.

## Details

Bucket: `highest`. The question can hide that confirming destroys a whole sandbox with unpushed work, and its text is
the limit of what the user agrees to. Mitigating: the clipped line can be scrolled, and the whole-sandbox question's
button says so and starts on Cancel. The heights are estimates, not rendered.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-prompt-operations-1/f2`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The filter "Dialog explanations out of view but reachable by scrolling" was considered and
not used. An agent can set a long title, what is hidden is a destructive action's consequence, and the clipped title
itself cannot be scrolled by keyboard, which the filter excludes. R-66F7N says the question's own words are always
whole, so it does not accept this.

Location: `crates/gui/farhelm-gui/src/prompt.rs:1136`

The anchored question caps its text at 233 px (prompt.rs:181) and makes every Line::Sentence shrinkable and scrolling
(prompt.rs:1136-1145, min_h_0 + overflow_y_scroll), while only Line::App stays whole (flex_none, :1135). That assumes a
sentence is just a quoted title. The environment Delete's consequence is itself a sentence:
session_list/environment_delete.rs:189-199 builds it with HostSentence::new(..).text(lane_consequence()) and appends the
resource name, and session_list/delete.rs:179 adds it as the first line, followed by the quoted title, a second
sentence. Flex shrink is shared in proportion to each line's natural height, so the longer the title, the more the
warning loses. Estimate at 288 px and 12 px text (about 45 characters and 19.4 px a line): whole_delete_warning
(environment_ui.rs:1341) plus the name is about 9 lines, 175 px; a 2,000 character title is about 45 lines, which leaves
the warning about 2 of its 9 lines. Titles of a few hundred characters already hide the last lines, and in the session
lane the last sentence is the one saying the entire sandbox and its files go if this is the last session
(environment_ui.rs:1301). Titles may be up to 64 KiB (farhelm-proto/src/text.rs:23) and an agent can set them. The
session lane starts on Confirm (delete.rs:180-184 starts on Cancel for the whole lane only), so Delete then Enter
answers with the warning clipped. Also, Page Up and Page Down follow only the first sentence (prompt.rs:1124-1126),
which here is the warning, so the clipped title has no keyboard way to scroll (R-W4PPP). Why wrong: R-66F7N
(prompt/CONTRACT.md) says the question's own words are always whole and a line naming a host value, a quoted session
title, gives up the height; the module docs (prompt.rs:115-123) give the reason, that the app's lines carry the
consequences. R-MSEN9: the answer authorizes only what the prompt on screen said. Tests:
prompt_tests.rs::an_anchored_question_quoting_a_huge_title_keeps_its_answers_in_the_window and
session_list/menu_tests.rs::a_huge_title_leaves_the_delete_questions_words_and_answers_whole cover the shape whose
consequence is an app line; neither uses an environment session. How to verify: run the first test's checks with the
environment question's lines. Fix: put the resource name on a line of its own (or beside the title) so the warning is an
app line, or let a sentence be marked as never shrinking; add the environment case to the huge-title test.

Reviewer's bucket suggestion: highest. The question can hide that confirming destroys a whole environment with unpushed
work, and AGENTS.md says a destructive confirmation's text is the limit of what the user agreed to. Mitigating: the
clipped line can be scrolled, the whole lane's button reads 'Delete session and sandbox' and starts on Cancel. If those
are judged enough, it is high. Confidence: likely; the shrink arithmetic is from source and was not rendered. Possible
cover: none known.

The shared line is deliberate, its effect is not. `Asked::consequence` in environment_delete.rs is documented as the
lane's consequence and then the environment name, `ui.resource_label` (environment_ui.rs:1393) appends the name, and
`a_connected_sandboxs_delete_asks_its_farhelm_and_says_what_stays` (environment_delete_tests.rs) pins the joined label.
The doc of `question()` in delete.rs, however, says the title is on a line of its own so that a long title can never
push the consequence out of view. Joining the name turns the consequence into a host-value line, which the prompt lets
shrink. Bulk rows use `lane_consequence` alone, so a separate name line would lose nothing.

The rules this touches also include R-CGF1W (CONTRACT/environments-sandbox-sessions.md: the confirmation says that the
last session takes the sandbox and every file with it) and R-HE8FA (the whole-sandbox warning). Suspend is not affected:
its warning is an app string (session_list/environment.rs `question()`).
