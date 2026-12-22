# Recent setup footer's headings "Custom approval flags" and "Wrapper prefix" reach no screen reader

Reviewed commit: adc830f95a07bf32ccaa37f1d8e6be131d19b521

## TLDR

The launcher's footer reveals a highlighted recent setup's full Custom approval flags and wrapper prefix before Enter. A
screen reader gets both values, but not the headings above them, so it does not hear which value is which.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

The review also found the two values themselves silent. That part is fixed: a plain label now exposes its name as the
text a screen reader reads. What remains is in `Launcher::recent_permission_footer`
(`crates/gui/farhelm-gui/src/launcher/view/search.rs`): its `section` closure draws each heading as a plain string
(`.child(label)`), with no id and no role, so GPUI puts it in no accessibility tree.

How to verify: in `crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs`, look for a recorded node with a role
whose name or value is "Custom approval flags" or "Wrapper prefix". There is none.

Fix: give each heading an id, `Role::Label` and its words as the name, or name each value with its heading ("Custom
approval flags: ...").

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `launcher-and-templates/f3` (finding), group `launcher-and-templates`, findings log line 12
