# Wayland multi-cursor paste from another app over an escaped command name at a non-active cursor keeps Completed intact

Reviewed commit: 53c1ba6cd25e4b6e9cbed97ff9ceebaa4ba09d73

## TLDR

On Wayland, if a user Tab-completes an agent command whose name contains hidden/bidi characters, places a second cursor
(Alt+click) over that escaped name while keeping the primary cursor after it, and pastes the exact same escaped spelling
from another application, Farhelm cannot inspect the clipboard synchronously or see the second cursor, so Enter still
sends the hidden raw command name rather than the literal pasted text.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Independent drop check (`DR3`): `DISAGREE` on dropping under `R-51AQN`
(`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:390-393`). `R-51AQN` describes the implemented predicate (*"whose
text the editor reads in time"*) without stating the Wayland cross-application multi-cursor gap as accepted or
explaining why; the limitation is only noted in a code comment (`slash.rs:720-722`), and `R-3K9DF`
(`components/CONTRACT.md:173-176`) states no exception.

### Wayland multi-cursor paste from another app over an escaped command name at a non-active cursor keeps Completed intact

Reviewer record `slash-command-submission/f3` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:720-732`.

Reviewed commit: 53c1ba6cd25e4b6e9cbed97ff9ceebaa4ba09d73 (verified at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other (narrow edge case requiring Wayland + Alt+click multi-cursor + pasting identical escaped text
from another app; logged as finding rather than candidate solely because it touches the R-3K9DF raw-name boundary where
commissioner drop-check review applies) Confidence: confirmed proposed_drop: spec_accepted —
crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md, R-51AQN: "For a name the escaping changed, a paste that lands in
the name, or whose text the editor reads in time and repeats the name's escaped spelling anywhere in the draft, also
ends the identity, even one that leaves the text as it was, since the editor reports only its active selection and
pasted text must go out as written (R-3K9DF); a paste after the name that does not repeat it keeps it, as typing does."
(Also explicitly documented as an accepted multi-cursor limitation in
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:720-722`: "Two multi-cursor cases stay unseen: on Wayland a paste of
another application's text at a second cursor, whose text is not known in time (`TextInput::on_paste`), and a paste at a
second cursor of the very characters it replaces inside the name, which leaves the name as Farhelm wrote it.")
possible_cover: none TLDR: On Wayland, if a user Tab-completes an agent command whose name contains hidden/bidi
characters, places a second cursor (Alt+click) over that escaped name while keeping the primary cursor after it, and
pastes the exact same escaped spelling from another application, Farhelm cannot inspect the clipboard synchronously or
see the second cursor, so Enter still sends the hidden raw command name rather than the literal pasted text. Details:
`TextInputState::selected_range` (`crates/gui/farhelm-gui/src/components/text_input.rs:404-411`) returns only the active
selection (`self.selections.active()`), and on Wayland `cx.read_from_clipboard()` returns `None` for another
application's clipboard so `DirectAgentView::composer_paste`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:2954-2985`) passes `""` to `Completed::pasted_over`
(`crates/gui/farhelm-gui/src/direct_agent/slash.rs:725-732`). If the active cursor is at or past `self.spelled.len()`
while a second cursor selects the escaped name `0..self.spelled.len()` and Kit's async clipboard insert replaces that
slice with identical escaped text (and appends after the space at the active cursor), `pasted_over` returns `false`,
`Completed::intact` still holds, and Enter sends the raw name. Logged with `proposed_drop` because `R-51AQN`
deliberately scopes the text check to "whose text the editor reads in time" and `slash.rs:720-722` documents this exact
limitation.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-command-submission/f3` (finding), group `slash-command-submission`, findings log line 4
