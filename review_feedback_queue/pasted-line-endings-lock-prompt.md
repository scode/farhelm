# Pasting Windows line endings, or using a joined emoji, locks the prompt being written

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While writing a first prompt in the launcher, pasting text with Windows line endings, an emoji made of joined parts, or
a Persian word with a zero-width non-joiner turns the box read-only and redraws the text with escape codes. It cannot be
edited or undone. With Windows line endings the launch is refused as well, so the user must clear the prompt and write
it again. A template's initial prompt locks in the same way at the next key.

## Details

Bucket: `high`. An ordinary paste leaves a prompt that can be neither edited nor launched, and the only way on deletes
it. Only unsent text is lost, which the bucket rules keep out of highest; the template half alone was suggested as
other.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-3/f7`, `gui-templates-3/l2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-C4JRZ and R-FFS9P cover invisible formatting in template prompts and editor fields, and
describe showing it escaped and read-only. Neither says that text being typed locks, and neither covers New's own
prompt. The queued trailing-template-editor-paste-leaves-hidden-chars-unescaped.md is about the same Editor::typed code
but reports the opposite complaint (the lock comes too late).

Location: `crates/gui/farhelm-gui/src/launcher/view/shown_text.rs:173`,
`crates/gui/farhelm-gui/src/templates/editor.rs:495`

#### The launcher's Initial prompt

Input::spelling gives Prompt Spelling::Lock { multiline: true } in every mode and whatever the text's source
(shown_text.rs:173). The field's Changed handler puts the text in the draft and, as Prompt is not Raw, calls sync_fields
at once (view.rs, the _fields subscription). sync_fields calls set_read_only(true) and set_text with escaped(raw)
(view.rs:1290-1300; shown_text.rs shown()). needs_escaping exempts only \n and \t (shown_text.rs:75-80);
is_presentation_unsafe holds every control character, so \r, plus U+00AD, U+200B-U+200F (the joiner U+200D and
non-joiner U+200C) and U+FEFF (crates/farhelm-proto/src/text.rs:86-119). text_input.rs:62-63 records that a pasted \r\n
keeps its \r in a multi-line field. Once anything triggers the escape, escaped() spells the newlines too (\<U+000A>).

Launch: agent_refusal runs check_initial_prompt (request.rs:405-406), which refuses every control character but newline
and tab (crates/farhelm-proto/src/launcher.rs:543-556), so \r is refused; the joiners and U+FEFF are not control
characters and pass.

Undo cannot help: set_text clears the history (text_input.rs:625-654) and Kit's replay_history returns when the field is
not editable (gpui-base-1.1.0 state.rs:3952-3956). Copying from the box yields the escaped text.

R-C4JRZ (CONTRACT/session-creation.md:79) reads 'A template prompt holding invisible formatting shows escaped and
read-only until cleared; plain newlines and tabs stay editable.' It is about a template's prompt, not one being typed.
shown_text.rs's module doc gives the reason for locking as 'editing the spelling would turn the escape text into new
launch words'; the Editable spelling in the same file already avoids that by decoding edits. The direct agent's prompt
editor takes the opposite care and keeps the user's joined emoji (direct_agent/tests.rs
a_cleared_draft_keeps_the_users_joined_emoji).

Test gap: view_tests.rs agent_launch_text_holding_invisible_characters_shows_escaped covers only a prompt already in the
draft at opening. No test types or pastes such a character into the prompt.

Verify: open New, type some words in Initial prompt, paste 'one\r\ntwo', and try to type on or launch.

The template editor has the same design fault in separate code. Both judge the field's current text, typed text
included, by is_presentation_unsafe with only \n and \t exempt, and lock the field instead of only a loaded value. The
launcher decides it in shown_text.rs (needs_escaping, Input::spelling) and locks on the same edit; the template editor
decides it in templates/fields.rs:349-355 (Field::read_only) and locks at the next edit, throwing that key away
(templates/editor.rs:495-498). Turning \r\n into \n on paste in the shared text field (components/text_input.rs) would
cure the line-ending half of both. The joined emoji and non-joiner half needs a change in each place.

Fix: normalize \r\n on paste, and use the Editable spelling for the prompt or lock only a loaded prompt the user has not
edited.

Confidence: confirmed by source; not executed.

Possible cover: R-C4JRZ, for template prompts only.

#### The template editor's initial prompt

typed() (editor.rs:487-501) judges read_only(which) on the draft before the edit, so the edit that brings the character
in is applied. From then on Field::read_only (templates/fields.rs:349 on) is true for the prompt: is_presentation_unsafe
(crates/farhelm-proto/src/text.rs:86-119) counts every control character, so \r, and U+200B..U+200F; only \n and \t are
exempt. Kit's multi-line paste keeps \r (crates/gui/farhelm-gui/src/components/text_input.rs:62-63; gpui-base 1.1.0
insert_clipboard). The next Changed event takes the refusing branch (editor.rs:495-498): sync_inputs puts back the
escaped spelling and sets the input read-only. Saving a prompt with \r is refused by check_initial_prompt
(crates/farhelm-proto/src/launcher.rs:543-556); one with ZWJ or ZWNJ passes. The editor's other text fields lock the
same way, except that Kit turns line endings into spaces there.

The two places share no lock code, so fixing one leaves the other.

Fix: normalize \r\n on paste; lock only a value that was loaded and not yet edited; let the locking edit be undone.

Confidence: confirmed by source, not executed.

Possible cover: R-FFS9P says invisible formatting in editor text fields is shown escaped and read-only and that removing
and adding the field replaces it. It gives keeping a raw value through unrelated saves; it does not say text being typed
locks.

`trailing-template-editor-paste-leaves-hidden-chars-unescaped.md` is about the same function. One of its proposed fixes
would lock the field on the paste itself, which would make this problem immediate; decide the two together.
