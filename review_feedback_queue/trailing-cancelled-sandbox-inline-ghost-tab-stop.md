# Cancelled launcher sandbox creation prompt leaves a ghost tab stop and hides refusal alerts

Reviewed commit: f69dc6008c53e45914a6985bd166a3d41b6687d4

## TLDR

After cancelling the launcher's "Create a sandbox for this session?" confirmation with Cancel or Escape, pressing Tab
lands on an invisible, empty "Creation confirmation" region in the launcher's footer (with extra footer spacing), and
any subsequent refusal that does not reset the draft—such as selecting or triggering an inapplicable template—is
silently swallowed behind the answered empty prompt.

## Details

Bucket: `high` (borderline `high`/`other`: every Cancel or Escape of the inline sandbox creation prompt injects a
focusable empty tab stop into Tab order, and picking an inapplicable template afterwards silently hides the refusal
alert against `R-0GZCQ`; triage may lower to `other` if the refusal-swallowing path is judged uncommon enough).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Launcher::sandbox_inline` omits `inline.is_open(cx)`

Reviewer record `sandbox-create-flows/f1` (finding, log line 12); location:
`crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:188-192` and
`crates/gui/farhelm-gui/src/launcher/view.rs:1205-1208,3144-3162,3289-3291`.

- Reviewed commit: `f69dc6008c53e45914a6985bd166a3d41b6687d4`
- Suggested bucket: `high` (borderline `other`/`high`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source analysis only; not executed in tests.

`Launcher::sandbox_inline(&self)` (`sandbox_question.rs:188-192`) returns
`self.sandbox.as_ref().and_then(|state| state.inline.as_ref())` without filtering by `inline.is_open(cx)`. Its siblings
`Launcher::yolo_inline` (`yolo_question.rs:317-322`) and `Launcher::hook_inline` (`hook_question.rs:233-239`) both apply
`.filter(|inline| inline.is_open(cx))`.

Pressing Cancel or Escape on the inline sandbox prompt sets `Prompt.answered = true` (`prompt.rs:850`), so
`Prompt::render` (`prompt.rs:1030-1033`) draws an empty `div()` with no controls, while `Launcher.sandbox` remains
`Some(...)` until `Launcher::changed` (`view.rs:1072`) or `Launcher::submit` (`view.rs:1626`). Commit `f69dc600` wraps
`self.sandbox_inline()` in `sandbox_question::scrollable_question` (`view.rs:3144-3146`) and adds
`if self.sandbox_inline().is_some() { frame = frame.notices_stop("Creation confirmation"); }` (`view.rs:3289-3291`).

Two concrete defects follow after Cancel or Escape:

1. Because `sandbox_inline()` still returns `Some`, `notices` (`view.rs:3153-3161`) stays `Some` around an empty `div()`
   (adding an 8 px footer gap) and `frame.notices_stop("Creation confirmation")` calls `region_with_stop`
   (`components/dialog.rs:675,728-761`). With zero tab stops inside the answered `Inline`, `holds_stops` is `false`, so
   `region_with_stop` inserts a live, invisible, focusable `Role::Region` tab stop labelled `"Creation confirmation"`
   into Tab order.
2. Applying an inapplicable template (via template selection or a number-key shortcut) enters `apply_batch`'s
   `Err(refusal)` branch (`view.rs:1205-1208`), which sets `self.note = Some(Note::Refusal(refusal))` without calling
   `self.changed(cx)`. Because `question` (`view.rs:3140-3152`) still evaluates to `Some(scrollable_question(...))`,
   `let last = question.or(alert);` (`view.rs:3162`) drops `alert` and shows nothing to the user (violating `R-0GZCQ`).
   `or_else(|| self.hook_inline(cx)...)` (`view.rs:3148`) is likewise shadowed while `sandbox` stays answered.

How to verify: Open the launcher on New sandbox, trigger the creation confirmation, press Cancel or Escape, inspect the
accessibility/focus tree for a `"Creation confirmation"` `Role::Region` stop, and then apply an inapplicable template
without editing the draft first (its refusal alert does not render).

Fix: Change `Launcher::sandbox_inline(&self, cx: &App)` to filter with `.filter(|inline| inline.is_open(cx))` (matching
`yolo_inline` and `hook_inline`) and pass `cx` at both call sites in `launcher/view.rs:3145` and `:3289`.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `sandbox-create-flows/f1` (finding), group `sandbox-create-flows`, findings log line 12
