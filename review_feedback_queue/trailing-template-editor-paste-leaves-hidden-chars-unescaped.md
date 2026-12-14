# Pasting hidden characters into template editor flags leaves the box unescaped and editable until later edit or save

Reviewed commit: f9a21296fb447ffffc6f28e8b74b7259d88a38c3

## TLDR

If you paste invisible or direction-changing characters into a template's Custom permission flags box, the warning and
escaped argument preview appear immediately, but the input box itself stays unescaped and editable until you type again
or click Save.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Pasting hidden characters into template editor flags (or other text fields) leaves the input box unescaped and writable until a later edit or save

Reviewer record `acp-failed-and-flags/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/templates/editor.rs:466`.

Reviewed commit: f9a21296fb447ffffc6f28e8b74b7259d88a38c3 Suggested bucket: other (could be considered security-adjacent
if a user pastes bidi-spoofed flags or wrapper text from untrusted output and clicks Save while ignoring both the
immediate escaped-field warning hint and the escaped argument pills under the flags box; because the warning hint and
escaped pills already appear immediately on screen, the established impact is UI inconsistency/correctness rather than
silent spoofing — evidence that a user can save bidi-spoofed text without warning would move this to highest)
Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Pre-existing in `Editor::typed` for other
template text fields, newly exposed on Custom permission flags (`Text::Flags`) by this commit adding
`Field::Permissions.read_only`. TLDR: If you paste text containing invisible or direction-changing characters into a
template's Custom permission flags box (or another template text field), the warning below immediately says the
characters are shown as escapes and read-only, yet the input box itself keeps displaying the raw unescaped text and
stays editable until you type again or click Save — at which point your next keystroke (even Backspace) is discarded and
the box abruptly locks. Details: In `crates/gui/farhelm-gui/src/templates/editor.rs:466-480`, `Editor::typed` checks
`self.read_only(which)` before calling `apply_text(&mut self.draft, which, text)`, then only calls `cx.notify()` without
calling `self.sync_inputs(window, cx)`. When the user pastes a value containing a presentation-unsafe character (for
example `--mode ask\u{200b}me` or `\u{202e}--yolo`) into `Text::Flags` (`templates-flags`), `apply_text`
(`editor.rs:1404`) stores those raw words in `self.draft.fields.permission_flags`, which immediately makes
`Field::Permissions.read_only(&self.draft.fields)` (`crates/gui/farhelm-gui/src/templates/fields.rs:384-390`) return
`true`. On the ensuing render: (1) `rows.rs:211-221` displays the `templates-permissions-escaped` hint claiming the
characters are shown as escapes and the field must be removed to replace them; (2) `editor.rs:1059-1063` switches
`CustomFlags` to `self.stored_flags_text()` (so the parsed pills below render escaped); but (3) the `TextInputState` in
`self.inputs.get(&Text::Flags)` still contains the raw unescaped text and still has `read_only == false`, violating
`CONTRACT/templates.md` `R-FFS9P` ("In every template editor text field ... invisible formatting is shown escaped and
read-only"). If the user then presses Backspace or types again, `typed()` sees `self.read_only(which) == true`, drops
the edit, and only then calls `self.sync_inputs(window, cx)` to escape and lock the input. The same gap applies to
pasting hidden characters into the other `read_only`-capable editor fields (`Text::TemplateName`, `Field::Wrapper`,
`Field::Model`, `Field::Prompt`, `Field::Destination`, `Field::Name`, `Field::Command`, `Field::Resume`). Verification:
in `editor_tests.rs`, open a template with Custom approvals, simulate pasting `--mode ask\u{200b}me` into
`templates-flags`, settle, and assert `drawn(cx, "templates-permissions-escaped")` is true while `flags_text(cx)` is
still unescaped raw text rather than `farhelm_proto::text::escaped(...)`. Fix: in `Editor::typed`, after
`apply_text(&mut self.draft, which, text)`, if `self.read_only(which)` became `true`, call
`self.sync_inputs(window, cx)` immediately so the input transitions to its escaped, read-only state on the same frame
the hint appears (or refuse/strip before committing if pasting hidden characters should not lock an editable field).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-failed-and-flags/f1` (finding), group `acp-failed-and-flags`, findings log line 1
