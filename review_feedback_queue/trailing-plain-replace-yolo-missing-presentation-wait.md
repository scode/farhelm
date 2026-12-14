# Plain Replace inline YOLO confirmation omits wait_until_shown

Reviewed commit: 404271a3278cb90debdd539acf7b071c8318d0cf

## TLDR

When plain Replace is refused because the host asks before YOLO launches, the inline YOLO confirmation opens from that
background reply without waiting for its first frame to appear on screen, so Tab then Enter or Space before presentation
can confirm "Start, and don't ask again on this host" or "Start YOLO session anyway".

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Plain Replace YOLO question omits wait_until_shown before accepting answers

Reviewer record `visible-ctrl/f4` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:525`.

Reviewed commit: 404271a3278cb90debdd539acf7b071c8318d0cf Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: When a plain Replace is refused because the host asks before YOLO launches, the inline
YOLO confirmation opens from that background reply without waiting for its first frame to reach the screen. Tabbing and
pressing Enter or Space before the prompt is shown can immediately confirm "Start, and don't ask again on this host"
(permanently disabling YOLO confirmations on that host and replacing the session) or "Start YOLO session anyway".
Details: Note: `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs` was not itself modified in the 6 group
commits, but sits directly on the `prompt/CONTRACT.md` (`404271a3278cb90debdd539acf7b071c8318d0cf`, R-TS3VJ) and
`launcher/view/` (`15726900db24ed1587c33ce0fa48af6d5b0fc977`) boundary audited in this group. In
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:477-526`, `question(...)` calls `.starts_on_cancel().loud()`
without `.wait_until_shown()` (unlike `hook_question.rs:313` and `hosts/add.rs:654`, whose doc comment at
`prompt.rs:372-374` says: "Require the first wording to reach the screen before accepting a consequential answer. Use
this when a background reply can open the question during keyboard input."). In `Prompt::build`
(`crates/gui/farhelm-gui/src/prompt.rs:1822-1837`), `wait_until_shown == false` initializes `wording = 0` and
`drawn_wording = 0`. When the launcher opens the question (`Launcher::ask_pending_yolo`), `Launcher::render`
(`launcher/view.rs:2644`) happens to call `state.show_request(...)` -> `inline.refresh_value(...)` on the first draw,
changing `ask.source` from `None` to `Some(source)` and incrementing `wording` to `1`. When plain Replace asks the same
question asynchronously after a helm `YoloConfirmation` refusal (`session_list/replace_yolo.rs:249` ->
`launcher/entry.rs:564` -> `yolo_question::ask_question`), `show_request` / `refresh_value` is never called, so
`wording` remains `0 == drawn_wording` (`unseen == false` in `Prompt::answer`, `prompt.rs:843,856`). Concrete trigger
route (source-verified, not executed): (1) User triggers plain Replace on a session whose host asks before YOLO launches
(row menu, session header, or interrupted card) and has not moved on yet. (2) The helm replies with `YoloConfirmation`;
`replace_yolo::ask` calls `entry::ask_yolo_for_replace`, which creates the inline `Prompt` with
`wording = 0, drawn_wording = 0` and moves focus to `Cancel` on the page immediately (`prompt.rs:1673,1685`). (3) Before
GPUI presents the frame drawing the inline question, the user presses `Tab` (GPUI redraws the dirty window without
running `on_next_frame`, mounting the prompt's tab stops, then moves focus from `Cancel` to
`Start, and don't ask again on this host` — the very next tab stop when no guarded alternative is offered, e.g. custom
flags or command assertions — or to `Replace as guarded instead`, and another `Tab` reaches `Start, and don't ask again`
/ `Start YOLO session anyway`) and presses `Enter` or `Space`. (4) `Prompt::answer` sees `unseen == false` and
immediately dispatches the permanent YOLO opt-out write + Replace, or the one-off YOLO Replace, before the confirmation
ever reached the screen. Violates R-TS3VJ (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) and R-1QBY8
(`CONTRACT/destructive-consent.md`). Verification: in a GUI test mirroring `launcher/yolo_tests.rs`, open
`ask_yolo_for_replace`, simulate raw `Tab` then `Enter` before calling `show_next_frame`, and assert that neither the
host preference write nor the Replace retry runs until after presentation. Fix: chain `.wait_until_shown()` in
`yolo_question::question` (`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:525`).

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `visible-ctrl/f4` (finding), group `visible-ctrl`, findings log line 5
