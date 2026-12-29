# Shared GUI controls and focus feedback

## Goal

Fix four user-experience gaps in shared desktop GUI controls from the `user-experience-tweaks` effort so everyday
confirmations, unavailable controls, copy buttons, and terminal toolbar controls give clear feedback and keep keyboard
focus where the user expects it:

1. **In-flight progress in confirmation questions (`confirmed-question-freezes-without-progress.md`)**: While a fallible
   answer is running (such as Delete sandbox, Delete container, Remove host, Forget host, Import configuration, Delete
   template, or an inline fallible confirmation), show a non-interactive `"Working…"` progress row with a spinner inside
   the prompt (announced politely to assistive technology once per attempt) instead of leaving only greyed-out buttons
   for up to 20 seconds. Omit the Settings → Tensorlake form's own duplicate `"Working…"` line while its inline removal
   question is in flight. Keep the existing modal blocking and timely-refusal behavior intact (`R-GYPW2`, `R-TRBNN`); do
   not close host deletion questions early on `HostStateView::Deleting`.
2. **Keep and show hover help when clicking an unavailable control (`click-hides-disabled-button-reason.md`)**: When a
   user clicks an unavailable (disabled or busy) shared control that has hover help (`Button`, `IconButton`, `Checkbox`,
   `Select`, `MenuItem`, `OptionRow`, disabled button-role `MarkToggle`, or disabled `RadioGroup` option — not a
   `Button::refused` control that handles its own click, and not locked chat-form answer choices whose help only names
   the action), show its explanation immediately (or keep it visible if already shown) as pointer-owned hover help
   instead of hiding it until the pointer leaves and returns.
3. **Local confirmation on shared `copy_button` controls (`copy-buttons-never-confirm-click.md`)**: Give `copy_button`
   the same 1.5-second `"✓ Copied"` local confirmation (`CopyFeedback`, `CONFIRMATION`, `COPIED`) that `CopyField` uses,
   updating its visible label and accessible name to `"✓ Copied"` only for the text that click copied and reserving the
   wider of the resting label and `"✓ Copied"` so neighboring controls never shift. This covers all `copy_button`
   callers (host setup Copy plan, host last connection error Copy, uninstall notice Copy, approval card Copy ID and
   Copy, offline/ended draft and message Copy buttons, and terminal attachment Copy) without double-confirming
   `copy_button_then` callers that already render their own confirmation line.
4. **Keep terminal keyboard focus on Linux when clicking text-size buttons or bottom-bar copy fields
   (`linux-toolbar-click-takes-terminal-keyboard.md`)**: Prevent clicks on the terminal text-size `−` / `+` buttons and
   the session details bar's directory and command copy fields from stealing keyboard focus away from the terminal under
   the Linux click-focuses-controls rule, while keeping all of them reachable by Tab (`R-HD5JQ`) and keeping focus on
   them once focused by keyboard (`R-QTNR6`).

### Acceptance criteria

1. **Three reviewable draft PRs** in one linear stack based on `main@origin` (bookmarks
   `plan/shared-control-feedback/01-prompt-in-flight-progress`,
   `plan/shared-control-feedback/02-unavailable-click-hover-help`, and
   `plan/shared-control-feedback/03-copy-feedback-and-toolbar-focus`).
2. **PR 1 (`confirmed-question-freezes-without-progress.md`)**:
   - Any fallible answer (`ask_fallible`, `ask_inline_fallible`, `Question::fallible_alternative`) displays a
     non-interactive `"Working…"` progress status row with `components::Spinner` / `components::spinner_icon` while
     `self.in_flight` is true.
   - `Prompt` manages its `Spinner` handle with the shared render-time lifecycle
     (`ticker::is_active(window, cx) && self.in_flight`), placed before `Prompt::render`'s early return for an answered
     inline question so the handle is released immediately when the attempt settles, the prompt closes, or the window is
     inactive (`R-YHQG8`, `R-XNP4W`).
   - The progress text is announced politely (`Live::Polite`) once per attempt start (keyed by existing `self.failures`
     so a retry re-announces without adding another counter or repeating on spinner frames) and does not add an extra
     keyboard scroll tab stop (`R-73S9R`).
   - Settings → Tensorlake (`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs`) omits its own `"Working…"` line
     while its inline removal question is in flight (`Inline::in_flight`), avoiding duplicate `"Working…"` rows.
   - Existing `R-GYPW2` (remaining clauses), `R-TRBNN`, `R-VMEW7`, and `R-45WFZ` contracts remain intact (including
     keeping host deletion questions open until the helm's timely refusal, forget offer, success, or 20-second reply
     bound).
   - Updates `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-GYPW2` summary, detail, and `enforced_by`) and
     `prompt.rs` module docs, removes `efforts/user-experience-tweaks/confirmed-question-freezes-without-progress.md`,
     removes its bullet from `efforts/user-experience-tweaks/INDEX.md` and decrements the **Host setup and connections**
     count.
3. **PR 2 (`click-hides-disabled-button-reason.md`)**:
   - A mouse press on an unavailable (disabled or busy) shared control with hover help (`Button`, `IconButton`,
     `Checkbox`, `Select`, `MenuItem`, `OptionRow`, disabled button-role `MarkToggle`, and disabled `RadioGroup`
     options) shows its hover help immediately if not yet visible, or keeps it visible if already shown, as
     pointer-owned help (`by_focus = None`), resetting `pressed = false` on that hovered entry rather than marking it
     dismissed-until-leave.
   - Moving the pointer away hides the tooltip. Escape hides it where Escape already closes a tooltip: not while a
     focused terminal keeps the key (`R-X7RG1`, `R-Y35VV`), and with a layer open Escape goes to the layer. Clicking
     enabled controls, `Button::refused` controls, locked chat-form answers, or empty space retains existing
     dismiss-on-press behavior (`a_press_puts_a_controls_help_away_while_the_pointer_rests_on_it`). A secondary press
     that opens an enclosing layer's context menu still puts help away when that layer opens.
   - Clicking an unavailable control while another control's focus-owned help is showing replaces that focus help with
     the unavailable control's pointer-owned help (`R-42WBP`); clicking an unavailable control whose own focus help is
     already showing keeps it as pointer-owned help (`R-MJM9P`); clicking a focusable busy button on Linux shows its
     pointer help (`R-AXZPT`).
   - Updates `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (adds `R-NEW-HELP` with a freshly minted ID; updates
     `R-MJM9P` summary and detail, `R-KYSGE` detail, and `R-AXZPT` detail), `CONTRACT/desktop-chrome-and-ui.md`
     (`R-7WYCK` summary, detail, and `enforced_by`), and `layers/tooltip.rs` docs, removes
     `efforts/user-experience-tweaks/click-hides-disabled-button-reason.md`, removes its bullet from
     `efforts/user-experience-tweaks/INDEX.md` and decrements the **Sessions and window controls** count.
4. **PR 3 (`copy-buttons-never-confirm-click.md` + `linux-toolbar-click-takes-terminal-keyboard.md`)**:
   - Every `copy_button` instance confirms clicks locally for `CONFIRMATION` (1.5 seconds) by switching its visible
     label and accessible name (`aria_label`) to `COPIED` (`"✓ Copied"`), matching `CopyField` (no separate live-region
     announcement node), reserving the wider of the resting label and `COPIED` so clicking causes zero layout shift
     (including compact buttons and approval cards, `R-6DGH0`), restarting the timer on repeat clicks, and confirming
     only while the button's current text matches the text that click copied (so switching sessions or receiving a new
     connection error under a reused element id clears stale confirmation immediately). `copy_button_then` callers
     (`notices_bell.rs`, `components/command_well.rs` / Settings Tensorlake key) keep their own separate confirmation
     lines and do not double-confirm.
   - Terminal text-size `−` and `+` buttons (`terminal/text_size.rs`) and bottom-bar directory and command copy fields
     (`CopyField` using `focus::OnPress::KeepControl` directly) leave keyboard focus where it was when clicked under
     both macOS (`click_focuses_controls = false`) and Linux (`click_focuses_controls = true`), while remaining
     reachable via Tab (`R-HD5JQ`, `R-QTNR6`).
   - Updates `crates/gui/farhelm-gui/src/components/CONTRACT.md` (adds `R-NEW-COPY` with a freshly minted ID) and
     `CONTRACT/session-view.md` (adds `R-NEW-FOCUS` with a freshly minted ID), updates stale comments in
     `components/copy_button.rs`, `components/copy_field.rs`, `components/button.rs`, and `session_pane/header.rs`.
   - Existing GUI tests (including `session_pane/header_tests.rs`, `session_pane/details_tests.rs`,
     `session_pane/unavailable_tests.rs`, `components/tests/copy_button.rs`, and `components/tests/copy_field.rs`) are
     updated/added and pass; any GUI golden screenshots affected by reserved `"✓ Copied"` width on `"Copy"` buttons are
     inspected and updated cleanly (`scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`).
   - Removes `efforts/user-experience-tweaks/copy-buttons-never-confirm-click.md` and
     `efforts/user-experience-tweaks/linux-toolbar-click-takes-terminal-keyboard.md`, removes both bullets from
     `efforts/user-experience-tweaks/INDEX.md` and decrements the **Notifications and feedback** and **Keyboard and
     accessibility** counts, and removes this plan's `TODO.md` entry.
5. **Effort brief and docs fences respected**:
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan — do not edit `Status:`, direction,
     decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/planning.md` and `plans/.agents/executing.md` step 11).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"); add a brief factual note under `website/docs-notes.d/` only if a
     non-obvious nuance would otherwise be missed from the diff and `CONTRACT/`.

## Decisions already made

- **Scope and UX triage**: Drop out-of-scope polish, keep changes focused and unambiguous, and follow Product Council
  principles (`product-council/PRINCIPLES.md`).
- **Keep host deletion questions open until the helm replies (`R-TRBNN`, `R-GYPW2`)**: The original finding suggested
  closing a host deletion question as soon as `HostStateView::Deleting` is pushed. Code verification confirmed that
  `R-TRBNN` and `hosts/environment_tests.rs::a_deletion_the_helm_answers_at_its_bound_closes_the_question` intentionally
  keep the question open for timely refusals and `TensorlakeForget` offers until the helm answers or reaches the
  20-second `HOST_REPLY_BOUND`. Showing live progress inside `Prompt` solves the frozen appearance without breaking
  `R-TRBNN` or introducing unapproved overlap under Short UI operations.
- **Single `"Working…"` progress row in `Prompt`**: Rather than adding per-answer progress labels and per-provider
  wording across callers, every in-flight fallible question displays a single `"Working…"` row with a spinner (matching
  existing Settings progress text; the question title and pressed button remain visible and name the action). This
  eliminates dead labels on synchronous Trash retries, avoids conflicting progress text during Import, and keeps PR 1
  contained to `Prompt` plus hiding Tensorlake's duplicate `"Working…"` line while its inline question runs.
- **Show unavailable control help immediately on press**: Pressing any mouse button on a disabled or busy shared control
  with hover help shows its help immediately (or keeps it shown) as pointer-owned help rather than suppressing it until
  the pointer leaves. `Button::refused` (such as incomplete Launch, which handles clicks itself) and locked chat-form
  answers (whose help only names the action) keep standard hide-on-press behavior; a secondary press that opens an
  enclosing context menu still puts help away when that menu layer opens.
- **Self-contained, text-matched confirmation in `copy_button`, matching `CopyField`**: `copy_button` owns a keyed
  `CopyFeedback` in `Button::render` and confirms only while the button's current text matches the text that click
  copied (preventing stale `"✓ Copied"` across session switches on `copy-first-message` or replaced connection errors on
  `host-copy-failure-{id}`). It switches its visible label and `aria_label` to `"✓ Copied"` just like `CopyField`
  (adding no separate live-region node or click counter, per Product Council principle 16 and keeping both shared copy
  controls consistent), and leaves `copy_button_then` callers (`notices_bell.rs`, `components/command_well.rs`)
  unchanged.
- **`CopyField` always uses `focus::OnPress::KeepControl`**: `CopyField` has only one production caller (the session
  details bar), so changing its `focus::track` press mode directly avoids a single-value builder option while keeping
  Tab reachability (`R-HD5JQ`) and keyboard focus retention (`R-QTNR6`).
- **Execution mode**: No-workhorse mode (settled default for Farhelm plans).
- **Per-PR review gate**: Option 1 — a single fresh-context agent with the general charter on **`opus` at `high`
  effort** (default unless overridden in `## Decisions`).

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort findings**: The four findings under `efforts/user-experience-tweaks/`
  (`confirmed-question-freezes-without-progress.md`, `click-hides-disabled-button-reason.md`,
  `copy-buttons-never-confirm-click.md`, `linux-toolbar-click-takes-terminal-keyboard.md`) and the effort brief's scope
  constraints (`efforts/user-experience-tweaks.md`).
- **Binding repository constraints**:
  - `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-GYPW2`, `R-TRBNN`, `R-VMEW7`, `R-45WFZ`, `R-HJR7J`, `R-53Q3V`,
    `R-930QX`, `R-X70QV`, `R-JGR7C`, `R-PT006`, `R-MND9D`, `R-CYFE7`, `R-4V48E`) and
    `crates/gui/farhelm-gui/src/prompt/INTERNALS.md` (`R-YC8V2`)
  - `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-A7P8K`)
  - `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-F4JWS`, `R-T3YQ8`, `R-KYSGE`, `R-AXZPT`, `R-42WBP`, `R-FF25S`,
    `R-GXHZE`, `R-S87Y5`, `R-PKRA3`, `R-MJM9P`, `R-X7RG1`, `R-6E7NY`) and
    `crates/gui/farhelm-gui/src/layers/INTERNALS.md` (`R-7H79X`, `R-V54WN`, `R-3Q60E`)
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-KB6F9`, `R-665XY`, `R-CEG08`, `R-YHQG8`, `R-XNP4W`,
    `R-2HHWP`, `R-73S9R`, `R-GN61V`, `R-ZXHK1`)
  - `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-J71VR`, `R-GTEKC`, `R-8GH0R`, `R-QA2VK`) and
    `crates/gui/farhelm-gui/src/focus/INTERNALS.md` (`R-WRNKE`)
  - `CONTRACT/keyboard-focus.md` (`R-RXA7R`, `R-R6TZG`, `R-AMCX3`, `R-QTNR6`, `R-8E0C9`, `R-Y35VV`, `R-1Q5TH`,
    `R-FSJA7`, `R-4PAGG`)
  - `CONTRACT/session-view.md` (`R-HD5JQ`, `R-2RQ74`, `R-0JFPE`), `CONTRACT/terminal-links.md` (`R-3FK26`, `R-SPM3V`),
    `CONTRACT/file-links.md` (`R-1JGRX`), `CONTRACT/terminal-core.md` (`R-1G35Z`), `CONTRACT/desktop-chrome-and-ui.md`
    (`R-7WYCK`, `R-TNW54`, `R-RKT1Z`), `CONTRACT/destructive-consent.md` (`R-D49ES`), `CONTRACT/security.md` (`R-07RYQ`)
  - `.agents/spec-compliance-review.md`, "Short UI operations"
  - `website/AGENTS.md`, "Regular changes do not edit docs pages"
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation"
- **Planner-proposed implementation choices**:
  - Using `DialogFrame::footer_band` (for centered prompts) and the inline status slot above `prompt-answers` (for
    inline prompts) for the in-flight spinner + `"Working…"` line so no extra `DialogFrame::notices` scroll stop is
    created, reusing `Prompt::failures` as the live-region element key and the standard render-time `Spinner` lifecycle.
  - Carrying `unavailable: bool` on `layers::tooltip::Hint` (from `HoverHelp::unavailable`) so `hover_began`,
    `help_drawn`, and `pointer_pressed` keep their existing signatures and `help_drawn` refreshes it automatically.
  - Extending `Button::reserve_label` to size for the maximum width of both the visible label and the reserved label,
    keeping a text-matched `CopyFeedback` in `window.use_keyed_state` inside `Button::render` for `copy_button`.
  - Updating the two `session_pane/unavailable_tests.rs` fixtures that previously clicked `DIRECTORY_ID` only to move
    focus there so they focus it via `FocusNextControl`.

### Existing mechanisms reused or generalized

- `crates/gui/farhelm-gui/src/components/spinner.rs`: `Spinner::start(window, cx)`, `ticker::is_active(window, cx)`, and
  `spinner_icon(step, px(12.), ink)` for reduced-motion-safe, active-window-only animation (`R-YHQG8`, `R-XNP4W`).
- `crates/gui/farhelm-gui/src/components/dialog.rs`: `DialogFrame::footer_band` (pinned above the answer row without
  adding a keyboard scroll stop).
- `crates/gui/farhelm-gui/src/host_text.rs`: `HostSentence::announced(Live::Polite)` keyed by existing `self.failures`
  for polite prompt progress announcements (`R-AMCX3`).
- `crates/gui/farhelm-gui/src/layers/tooltip.rs`: `Hint`, `Hovered`, `pointer_pressed`, `put_tooltip_away`,
  `help_drawn`, and `show_tooltip_from` (already handles immediate display + root re-render so `TooltipOwner::track`
  records bounds).
- `crates/gui/farhelm-gui/src/components/copy_field.rs`: `CopyFeedback`, `CONFIRMATION` (1500 ms), `COPIED`
  (`"✓ Copied"`), and `focus::OnPress::KeepControl`.
- `crates/gui/farhelm-gui/src/components/button.rs`: `Button::reserve_label` and `Button::keeps_focus_on_press` (and
  `IconButton::keeps_focus_on_press`).

### PR slicing (3 bite-sized draft PRs, linear stack)

1. **PR 1 (`plan/shared-control-feedback/01-prompt-in-flight-progress`) — In-flight progress in `Prompt`**:
   - In `crates/gui/farhelm-gui/src/prompt.rs`:
     - Add `spinner: Option<components::Spinner>` to `Prompt<T>` (keep `in_flight: bool` and existing
       `failures: usize`).
     - Manage `self.spinner` with the repository's render-time pattern
       (`let spins = ticker::is_active(window, cx) && self.in_flight; if spins != self.spinner.is_some() { self.spinner = spins.then(|| Spinner::start(window, cx)); }`)
       at the top of `Prompt::render`, before the early return for an answered inline question so the handle is released
       on settle, close, and inactive windows without extra cleanup paths (`R-YHQG8`, `R-XNP4W`).
     - When `self.in_flight` is true, render a compact non-interactive progress row (`id("prompt-progress")`,
       `debug_selector(|| "prompt-progress".into())`, `spinner_icon(step, px(12.), theme::color(palette.fg_1))`, and
       `HostSentence::new(("prompt-progress-text", self.failures)).text("Working…").announced(Live::Polite)`). Place it
       in `DialogFrame::footer_band` for centered questions and right above `prompt-answers` for inline questions. Keep
       `Prompt::reason` cleared while in flight (as today) and keep all answer buttons `.busy(true)`.
     - Update `prompt.rs` module docs (currently describing an attempt only as busy answers), citing `R-GYPW2`.
   - In `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs`:
     - Omit the form's own `"Working…"` status line while its inline removal question is in flight (`Inline::in_flight`)
       so the user never sees two `"Working…"` lines stacked above each other; add a test covering this case.
   - Add tests in `crates/gui/farhelm-gui/src/prompt_tests.rs` covering centered and inline fallible prompts:
     `"Working…"` text and spinner presence while in flight, spinner handle cleanup on settle/close and inactive window,
     polite live announcement on first attempt and retry (via `self.failures`), no extra scroll stop added (`R-73S9R`),
     and disappearance when settled with refusal or success.
   - Update `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-GYPW2` summary, detail, and `enforced_by` per
     `### Must change`).
   - Remove `efforts/user-experience-tweaks/confirmed-question-freezes-without-progress.md` and its line in
     `efforts/user-experience-tweaks/INDEX.md` (decrementing **Host setup and connections**). Add a changelog fragment
     under `releasing/changelog.d/`.

2. **PR 2 (`plan/shared-control-feedback/02-unavailable-click-hover-help`) — Keep/show hover help when clicking
   unavailable controls**:
   - In `crates/gui/farhelm-gui/src/components/mod.rs` and `crates/gui/farhelm-gui/src/layers/tooltip.rs`:
     - Add `unavailable: bool` (default `false`) to `HoverHelp` (via
       `pub(crate) fn unavailable(mut self, unavailable: bool) -> Self`) and carry it on `layers::tooltip::Hint` (which
       derives `PartialEq`), so `with_hover_help` populates it and `help_drawn` refreshes it automatically with no
       signature changes to `hover_began`, `help_drawn`, or `pointer_pressed` (and no edits to `focus.rs`).
     - In `layers::tooltip::pointer_pressed`: after sorting `stack.hovered` with `innermost_first`, check whether
       `stack.innermost_with_help()` has `help.unavailable == true`.
       - If so: find that hovered entry (mutably), explicitly reset its `pressed = false` (so a second click on a button
         that just became busy after the first click does not stay suppressed), do not set `under.pressed = true`, set
         `stack.winner = Some(id)`, call `stack.put_tooltip_away()` (clearing any focus-owned help or pending wait from
         this or another control), clone `(owner, help)` out of the `stack.update` closure, and immediately call
         `show_tooltip_from(&owner, help, window.mouse_position(), window, cx)` so the explanation appears or stays
         visible as pointer-owned help. (If a secondary press also opens a surrounding context menu in bubble phase,
         opening that layer calls `put_tooltip_away()`.)
       - Otherwise (enabled control, `Button::refused`, locked chat-form answers, empty space), preserve the exact
         existing hide-and-suppress behavior.
     - Update `layers/tooltip.rs` module docs and `pointer_pressed` doc comment (citing the minted `R-NEW-HELP`,
       `R-MJM9P`, and `R-KYSGE`).
   - Mark unavailable controls with `.unavailable(...)` on their `HoverHelp`:
     - `crates/gui/farhelm-gui/src/components/button.rs`: `self.disabled || self.busy` (NOT `self.refused`; covers
       `Button` and `IconButton`).
     - `crates/gui/farhelm-gui/src/components/checkbox.rs`: `!enabled`.
     - `crates/gui/farhelm-gui/src/components/select.rs`: `!enabled`.
     - `crates/gui/farhelm-gui/src/components/menu_item.rs`: `self.disabled`.
     - `crates/gui/farhelm-gui/src/components/option_row.rs`: `self.disabled`.
     - `crates/gui/farhelm-gui/src/components/mark_toggle.rs`: `!enabled && self.role == Role::Button` (matching its
       `aria_disabled`).
     - `crates/gui/farhelm-gui/src/components/radio_group.rs`: `!state.enabled` (`!enabled[index]`).
     - (Leave `direct_agent/view/question_dock.rs` locked form options unmarked; their help only names the action, and
       the new rule's detail names this exclusion.)
   - Add tests in `crates/gui/farhelm-gui/src/components/tests/hover_help.rs` covering:
     - immediate display on clicking a disabled button before `HOVER_DELAY`;
     - keeping help visible when clicking a busy button whose pointer help already shows;
     - clicking a busy button whose focus help is showing keeps it as pointer-owned help that closes on leave
       (`R-MJM9P`);
     - clicking a focusable busy button under the Linux click rule shows its pointer help (`R-AXZPT`);
     - clicking an enabled button that becomes busy and then clicking it again resets `pressed` and shows help;
     - moving inside and clicking again keeps help visible; leaving hides it; Escape hides it with no layer open and
       focus outside a terminal (`R-X7RG1`, `R-Y35VV`);
     - replacing another control's focus help with pointer-owned help (`R-42WBP`);
     - disabled `OptionRow`, disabled button-role `MarkToggle`, and disabled `RadioGroup` option;
     - confirming enabled and `Button::refused` buttons still hide help on press.
   - Update `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (mint ID with `scripts/spec-for new-id` for `R-NEW-HELP`,
     and edit `R-MJM9P`, `R-KYSGE`, and `R-AXZPT` per `### Must change`; optionally add a brief `spec-lore/` layers
     `HISTORY.md` note explaining why unavailable controls are the exception to the 2026-12-24 press rule) and
     `CONTRACT/desktop-chrome-and-ui.md` (`R-7WYCK` summary, detail, and `enforced_by` per `### Must change`).
   - Remove `efforts/user-experience-tweaks/click-hides-disabled-button-reason.md` and its line in
     `efforts/user-experience-tweaks/INDEX.md` (decrementing **Sessions and window controls**). Add a changelog fragment
     under `releasing/changelog.d/`.

3. **PR 3 (`plan/shared-control-feedback/03-copy-feedback-and-toolbar-focus`) — `copy_button` confirmation and Linux
   terminal toolbar focus**:
   - **Shared copy button confirmation**:
     - In `crates/gui/farhelm-gui/src/components/copy_field.rs`: store the copied text in `Confirming`
       (`copied: SharedString` or `String`) and expose `pub(crate) fn confirming_text(&self, text: &str) -> bool` on
       `CopyFeedback` so a shared Copy button confirms only while its current text matches the text that click copied
       (fixing stale confirmation when switching sessions on `copy-first-message` or when a host retry replaces
       `host-copy-failure-{id}`).
     - In `crates/gui/farhelm-gui/src/components/button.rs` and `crates/gui/farhelm-gui/src/components/copy_button.rs`:
       - Generalize `Button`'s `reserved_label` sizer so the button reserves the maximum width of both `self.label` and
         `reserved` (for example, a flex column where the visible-height invisible sizer measures `self.label` and a
         zero-height `overflow_hidden()` invisible sizer measures `reserved`, with the visible group centered via
         `absolute().inset_0()`), ensuring zero layout shift whether the resting label is narrower than `"✓ Copied"`
         (`"Copy"`) or wider (`"Copy plan"`, `"Copy draft"`).
       - Give `copy_button` self-contained confirmation (via a crate-internal field on `Button` initialized by
         `copy_button`, keeping `copy_button`'s public signature unchanged and leaving `copy_button_then` unchanged):
         inside `Button::render`, obtain a keyed `Entity<CopyFeedback>` via `window.use_keyed_state`, wire `.on_click`
         to call `copy_button::write(&text, cx)` and `feedback.update(cx, |f, cx| f.confirm(&text, cx))`, reserve
         `COPIED` (`"✓ Copied"`), and while `feedback.read(cx).confirming_text(&text)` switch the visible label and
         `aria_label` to `COPIED` (matching `CopyField`, with no extra live-region node).
       - Update doc comments in `components/copy_button.rs` (remove stale `"Copy plan leaves its label unchanged"` and
         the sentence setting details-bar fields apart because they say `"✓ Copied"`), `components/copy_field.rs` (note
         the shared button's text-matched keyed state and `KeepControl`), `components/button.rs` (`reserve_label` and
         `keeps_focus_on_press`), and `session_pane/header.rs` (update the stale `reserve_label` workaround comment at
         line 1217 without restructuring the header).
       - Update/add tests in `crates/gui/farhelm-gui/src/components/tests/copy_button.rs` verifying `"✓ Copied"` visible
         label and accessible name, constant button width before and during confirmation (for short `"Copy"`, longer
         `"Copy plan"`, and compact buttons), 1.5 s expiry, timer reset on a second click, immediate clearing when the
         button's text changes under the same element id while confirming, and `clipboard_writes` count. Verify existing
         caller tests (`hosts/setup/tests.rs`, `hosts/uninstall/tests.rs`, `hosts/tests.rs`, `approvals/card_tests.rs`,
         `terminal/attachments/tests.rs`) still pass.
   - **Linux toolbar and details-bar click focus**:
     - In `crates/gui/farhelm-gui/src/terminal/text_size.rs`: add `.keeps_focus_on_press()` to both `SMALLER_ID` and
       `LARGER_ID` `IconButton`s.
     - In `crates/gui/farhelm-gui/src/components/copy_field.rs`: change `focus::OnPress::Control` to
       `focus::OnPress::KeepControl` directly in `CopyField::render` (no builder flag needed; `session_pane/details.rs`
       needs no edit).
     - In `crates/gui/farhelm-gui/src/components/tests/copy_field.rs`: verify clicking a `CopyField` leaves focus alone
       under both click rules while Tab still reaches it.
     - In `crates/gui/farhelm-gui/src/session_pane/header_tests.rs`: run the text-size focus test under both
       `set_click_focuses_controls(false, cx)` and `set_click_focuses_controls(true, cx)`.
     - In `crates/gui/farhelm-gui/src/session_pane/details_tests.rs`: add a test verifying clicking `DIRECTORY_ID` and
       `COMMAND_ID` leaves focus on the terminal under both click rules while Tab still reaches them and Enter copies.
     - In `crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs`: update
       `focus_elsewhere_stays_as_the_card_comes_and_goes` and `the_card_is_a_scroll_stop_that_tab_reaches` to move focus
       onto `DIRECTORY_ID` via keyboard navigation (`FocusNextControl`) instead of clicking it, preserving both tests'
       real assertions (`R-QTNR6` and the unavailable card's scroll stop).
   - **Spec updates**: Mint IDs with `scripts/spec-for new-id` and add `R-NEW-COPY` in
     `crates/gui/farhelm-gui/src/components/CONTRACT.md` and `R-NEW-FOCUS` in `CONTRACT/session-view.md` per
     `### Must change`.
   - **Goldens check**: Run `scripts/check-gui-goldens.py` (on a boat if the slot has them); if resting `"Copy"` button
     width reservation changes any rendered golden scenes as intended, visually inspect and update them via
     `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` per `plans/AGENTS.md`, "Trivial fixes
     go in the work, not the report".
   - Remove `efforts/user-experience-tweaks/copy-buttons-never-confirm-click.md`,
     `efforts/user-experience-tweaks/linux-toolbar-click-takes-terminal-keyboard.md`, both entries in
     `efforts/user-experience-tweaks/INDEX.md` (decrementing **Notifications and feedback** and **Keyboard and
     accessibility**), and this plan's `TODO.md` entry. Add a changelog fragment under `releasing/changelog.d/`.

### Validation approach

Follow `.agents/test-evidence.md` and the applicable check entries in `.agents/validation.md` (including recording
runtime tests through `python3 scripts/record-test-run.py`, running targeted `farhelm-gui` nextest filters per PR,
`cargo clippy` / GUI lints, `python -B scripts/check-test-sleeps.py` for changed Rust tests,
`python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, `dprint check` on changed
Markdown/config files, and `scripts/check-gui-goldens.py` when rendered button geometry changes).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new modal state machine,
changing host-deletion close timing, introducing a new tooltip overlay system, or duplicating `CopyFeedback` or
`Spinner`), run one fresh-context planning review at your own model and effort with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the request, settled decisions, outline, current diff, and proposed departure (what changed, why it is necessary,
and which simpler alternative was ruled out). Repeated corrective reviews of the same component also require reassessing
its necessity before another repair round. A close reuse-versus-duplication call that stays within agreed scope is a
routine fork: decide it after reassessment and log it as `DECISION`. Keep any same-model sub-agents on bounded units
inside the outline; if a sub-agent discovers an unapproved new mechanism mid-unit, it leaves that part unimplemented and
reports the dependency back honestly.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`.
The checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory; never fall back to an enclosing checkout if the nearest one fails). A checkout
matches when any of its remotes points at `scode/farhelm` (compared by host, owner, and name; SSH and HTTPS match, with
or without `.git`).

Before doing anything else — before touching any record or log — confirm that the nearest checkout matches
`scode/farhelm`. If it does not, stop immediately, write nothing (no log), and tell the caller to start from a checkout
of `scode/farhelm`. Every project file path in this goal file is relative to the executing checkout's root.

## Resume protocol

The working log is the plan's record `plan/shared-control-feedback` (`log.md` in the directory printed by
`cargo xtask records path plan/shared-control-feedback`, per `plans/.agents/outside-files.md`, "Files outside the
repository"), never a file beside the checkout.

Right after confirming the checkout and opening the claimed record (`plans/.agents/executing.md`, "Executing one plan",
steps 5–7), invoke the `agent-resumeable` skill with the resolved `log.md` path. If `log.md` already exists or open
`plan/shared-control-feedback/*` PRs exist, read the entire log and reconcile it against GitHub and VCS state (including
step 7's fresh-context resume check sub-agent) before continuing; never start over and never inspect another holder's
checkout or scratch directory (handoff notes live in the record's `notes/` directory). If neither exists, this is a
fresh start.

## Execution mode

Explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a lower effort than
your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because
no-workhorse mode was explicitly chosen, if `scode-galaxy-brain` is already active when this run starts, this goal file
is the express instruction to stop it.

Sub-agents at your own model and effort are allowed at your judgment when likely to finish sooner without costing
quality (for example, parallel read-only checks or isolated implementation splits in separate worktrees or jj workspaces
that you merge back; you still own the `jjstack` stack and every PR). Launch sub-agents natively when available, or
through `scode-harness-shellout` when a required model is unavailable natively.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
questions and delivery reports, whole-stack spec-compliance review, and the user-facing text review), the per-PR review
gate (which keeps its demanded model and effort), and scope reassessment (at your own model and effort) are required and
exempt from any delegation ban.

## PR discipline

Build a linear stack of three reviewable draft PRs using the `jjstack` skill. Set up the stack base per
`plans/.agents/executing.md`, "Executing one plan", step 6 (`main@origin` on a fresh start, or the plan's own open PRs
rebased once onto `main@origin` on resume; never another plan's PRs; never rebase mid-stack or before delivery per steps
6, 8, and 11).

Name bookmarks `plan/shared-control-feedback/<nn>-<short-name>` matching the PR slicing above. PRs stay drafts; never
mark a PR ready and never merge. If a PR in the stack (including one pushed by an earlier run) needs correction,
restructure that PR in place rather than stacking a fixup PR on top, and avoid churn across PRs. Follow `AGENTS.md`,
"Conventional Commits" and "Changelog fragments". Never edit `plans/`, `website/src/content/docs/`, or
`scripts/docs-shots/`. Before every push, follow `plans/.agents/executing.md`, step 9 (confirm your claim id via
`queue status`, push records before pushing the bookmark, and log pushed commits).

## Review gate

Before finishing any PR in the stack, delegate an independent review of that PR's changes to a **single fresh-context
agent on `opus` at `high` effort** (Option 1 — explicit demand). Launch natively if your harness supports `opus` at
`high` effort natively, or through `scode-harness-shellout` otherwise; `scode-harness-shellout` owns the launch
mechanics (do not invent an ad-hoc shell command).

Pass the reviewer:

- the executing checkout's root (filled in at run time),
- the commit range or bookmark to review,
- the relevant goal, settled decisions, and acceptance criteria,
- the private output file path in your scratch directory where findings go,
- the full verbatim text of `.agents/test-authoring.md` whenever the PR changes tests or test fixtures (`AGENTS.md`,
  "Tests and validation"), and
- this complete review charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the supplied private file,
> most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address what the reviewer finds before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do NOT
commission a per-PR spec-compliance review; the unit of spec-compliance review is the whole stack at step 11. At step
11, after the whole-stack spec-compliance review, run one holistic user-facing text review (`gemini-4-neon` at `high`
effort via Antigravity per `.agents/user-facing-text-review.md`) over the stack's net diff because this plan adds and
changes user-visible in-app wording (prompt progress and copy confirmation text).

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run. Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with
`realpath` at run time so every harness runs the same file.

- **Status file**: `farhelm-plan-shared-control-feedback-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/shared-control-feedback` record
  directory.
- **Watched paths** (each passed to `sample` as `--path`): the root of the executing checkout, the home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added). Interval: 60 seconds, with
  the script's default alert levels (filesystem under 5 GiB free, or under a quarter of its size for one smaller than 20
  GiB, or under 10% free while under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
- **Verification**: In each session before starting the real monitors, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler
  killed via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2` watched by its own
  observer armed first produces `STALE` within two intervals of the missed sample. Stop the throwaway runs afterward.
- **Claude Code**: Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at maximum timeout (30 minutes). Keep
  the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `check`.
- **Codex**: Arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs via `skillette-codex-wake-on-exit` (load
  `skillette` and follow that entry), then run `check`. On an observer callback (exit 10), acknowledge it, arm a fresh
  observer (and on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm
  a new sampler), then run `check` and act.
- **Acting on it**: On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, remove gated worktrees and
  build caches you own, wait for or kill the delegate most likely responsible, and resume launches only once `check`
  passes again; if nothing you own can free enough, log a blocker and keep launches paused. On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or an unreadable source, pause launches until monitoring is restored
  and `check` passes (stopping any hung sampler first so two never write the same status file); if a sampler dies again
  before writing a sample or stays unreadable, log a blocker and keep launches paused. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback**: If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `check` before launches and at boundaries (never poll on a timer or lengthen the interval). If
  `deno` is absent, there is no watchdog and launches stay paused until it is installed.
- **Lifecycle**: Record monitor handles, status and watched paths, and delivery mechanism in the working log and handoff
  notes. On resume, if the status file's heartbeat is fresh, stop the earlier session's monitors (via logged handles or
  the `pid` in the status file) before starting your own, ignore callbacks from earlier runs, and run `check` before the
  first launch. Stop owned monitors when the run ends.

## Decision logging

Record consequential design or implementation decisions in the `plan/shared-control-feedback` working log (`log.md`) as
they happen, tagged `DECISION` with the alternatives considered and why you chose the one you did.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery whenever the requested behavior and repository
constraints still hold.

Never ask the maintainer anything in conversation (`plans/AGENTS.md`, "Unattended means no questions"): no direct
questions, no harness question tools, no optional offers, and no confirmation prompts. Every fork goes one of two ways:
if it stays within agreed scope and specs, decide it, log `DECISION`, and carry on; if it requires a material scope
expansion, weakened guarantee, omitted required behavior, or an unlisted rule change that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push all consistent work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things the maintainer should know and
possible follow-ups belong in the delivery report, never as questions or blocks.

## Dependencies

None.

## Done criterion

The goal is achieved when all three draft PRs exist in one linear stack on the step-6 base, each has passed its `opus`
(`high`) review gate and required validation checks, all four resolved finding files are removed from
`efforts/user-experience-tweaks/` with matching entries and section counts updated in
`efforts/user-experience-tweaks/INDEX.md`, this plan's `TODO.md` entry is removed in the last code PR, and the latest
`## Decisions` entry (if any) is satisfied. Running the whole-stack spec-compliance review, running the holistic
user-facing text review, and delivering the report (including effort reassessment) are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", step 11); merging is the landing monitor's job.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Paths**:
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/prompt.rs \
    crates/gui/farhelm-gui/src/prompt_tests.rs \
    crates/gui/farhelm-gui/src/prompt/CONTRACT.md \
    crates/gui/farhelm-gui/src/settings/tensorlake_key.rs \
    crates/gui/farhelm-gui/src/layers/tooltip.rs \
    crates/gui/farhelm-gui/src/layers/CONTRACT.md \
    CONTRACT/desktop-chrome-and-ui.md \
    CONTRACT/session-view.md \
    crates/gui/farhelm-gui/src/components/CONTRACT.md \
    crates/gui/farhelm-gui/src/components/mod.rs \
    crates/gui/farhelm-gui/src/components/button.rs \
    crates/gui/farhelm-gui/src/components/checkbox.rs \
    crates/gui/farhelm-gui/src/components/select.rs \
    crates/gui/farhelm-gui/src/components/menu_item.rs \
    crates/gui/farhelm-gui/src/components/option_row.rs \
    crates/gui/farhelm-gui/src/components/mark_toggle.rs \
    crates/gui/farhelm-gui/src/components/radio_group.rs \
    crates/gui/farhelm-gui/src/components/copy_button.rs \
    crates/gui/farhelm-gui/src/components/copy_field.rs \
    crates/gui/farhelm-gui/src/components/tests/hover_help.rs \
    crates/gui/farhelm-gui/src/components/tests/copy_button.rs \
    crates/gui/farhelm-gui/src/components/tests/copy_field.rs \
    crates/gui/farhelm-gui/src/terminal/text_size.rs \
    crates/gui/farhelm-gui/src/session_pane/header.rs \
    crates/gui/farhelm-gui/src/session_pane/details_tests.rs \
    crates/gui/farhelm-gui/src/session_pane/header_tests.rs \
    crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs \
    efforts/user-experience-tweaks/INDEX.md \
    TODO.md
  ```
- **Product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part desktop-chrome-and-ui`
  - `python3 -B scripts/spec-for --part keyboard-focus`
  - `python3 -B scripts/spec-for --part session-view`
  - `python3 -B scripts/spec-for --part destructive-consent`
  - `python3 -B scripts/spec-for --part hosts-ui`
  - `python3 -B scripts/spec-for --part terminal-core`
  - `python3 -B scripts/spec-for --part settings-and-preferences`

### Must honor

- `R-KJ5VF`, `R-0GZCQ` (`CONTRACT/global.md`) and `R-SMCM7`, `R-F64VS` (`INTERNALS.md`): Shared controls behave
  consistently, failures stay visible, and no maintainer-confirmed decision is contradicted.
- `R-TRBNN`, `R-VMEW7`, `R-45WFZ`, `R-HJR7J`, `R-53Q3V`, `R-930QX`, `R-X70QV`, `R-JGR7C`, `R-PT006`, `R-MND9D`,
  `R-CYFE7`, `R-4V48E` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`), `R-YC8V2`
  (`crates/gui/farhelm-gui/src/prompt/INTERNALS.md`), and `R-A7P8K` (`crates/farhelm-helm/src/environment/CONTRACT.md`):
  Host deletion questions stay open until the helm's answer or 20-second reply bound; answers stay busy while in flight;
  refusal focus, re-arming, presentation limits, owner lifetime, reset closing, and held dismissals remain intact.
- `R-D49ES` (`CONTRACT/destructive-consent.md`), `R-1Q5TH`, `R-FSJA7`, `R-4PAGG` (`CONTRACT/keyboard-focus.md`),
  `R-6E7NY` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), `R-95N90`
  (`crates/gui/farhelm-gui/src/templates/CONTRACT.md`), and `R-NNAQK` (`CONTRACT/templates.md`): Modal confirmation
  questions, consent text, starting focus on Cancel, and guards for import and permanent deletion stay intact.
- `R-YBFYG` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`), `R-ERKQK`
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), `R-WTXW1` (`CONTRACT/settings-and-preferences.md`): Running
  work ownership and best-effort saves are unchanged.
- `R-X7RG1` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), `R-Y35VV` (`CONTRACT/keyboard-focus.md`): Escape keeps
  its layer, dictation, and terminal priority order, and a focused terminal keeps its keys.
- `R-F4JWS`, `R-T3YQ8`, `R-42WBP`, `R-FF25S`, `R-GXHZE`, `R-S87Y5`, `R-PKRA3`
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), `R-7H79X`, `R-V54WN`, `R-3Q60E`
  (`crates/gui/farhelm-gui/src/layers/INTERNALS.md`), and `R-TNW54`, `R-RKT1Z` (`CONTRACT/desktop-chrome-and-ui.md`):
  One tooltip shows at a time, innermost control wins, latest call wins, and hover wait, placement, redraw, and covering
  rules stay unchanged.
- `R-RXA7R`, `R-R6TZG`, `R-AMCX3`, `R-QTNR6`, `R-8E0C9` (`CONTRACT/keyboard-focus.md`): The click that activates a Mac
  window does nothing else; status text reaches assistive technology without repeating on redraw; the terminal never
  takes focus from a focused control.
- `R-J71VR`, `R-GTEKC`, `R-QA2VK`, `R-8GH0R` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`) and `R-WRNKE`
  (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`): All focus moves and tracking go through the shared focus
  coordinator (`focus::track` / `focus::track_button` with `OnPress::KeepControl`).
- `R-73S9R`, `R-GN61V`, `R-YHQG8`, `R-XNP4W`, `R-2HHWP`, `R-KB6F9`, `R-665XY`, `R-CEG08`, `R-ZXHK1`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-1JGRX` (`CONTRACT/file-links.md`), and `R-07RYQ`
  (`CONTRACT/security.md`): Prompt progress adds no scroll stop or caller option and stays pinned in `footer_band`;
  `Spinner` ticks only in active windows and stops under reduced motion; copy deadlines keep using `ticker::after`;
  every copy goes through `copy_button::write`; `Button::refused` keeps taking clicks; theme tokens only and goldens
  stay current; host text stays escaped.
- `R-6DGH0`, `R-ZGZWJ` (`CONTRACT/agent-cli-approvals.md`), `R-PQ114`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-EN4P4` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`),
  `R-QGTVP` (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`): Copy confirmation never shifts an approval card's
  answers, and Copy buttons on cards and the upload strip keep leaving focus alone.
- `R-HD5JQ`, `R-2RQ74`, `R-0JFPE` (`CONTRACT/session-view.md`), `R-3FK26`, `R-SPM3V` (`CONTRACT/terminal-links.md`),
  `R-0Y33Y` (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`): Bottom-bar copy fields stay in Tab order, ellipsize
  before name/host, confirm for about 1.5 seconds, fail silently on clipboard error, and presses in the pane still count
  as interaction.
- `R-1G35Z` (`CONTRACT/terminal-core.md`), `R-WNZFC`, `R-KG94Z` (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`):
  Text-size stepping (9–28 pt) and behavior other than click focus remain unchanged.

### Must change

Routine feature and module spec updates that follow directly from the settled behavior (none meet
`.agents/spec-compliance-review.md`, "Rules that need the maintainer"). Placeholder IDs (`R-NEW-HELP`, `R-NEW-COPY`,
`R-NEW-FOCUS`) are minted with `scripts/spec-for new-id` when the owning PR edits each spec file.

1. **`R-GYPW2` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`)** — edited in PR 1:
   - Current summary:
     `An answer that can fail keeps its question open and all answers frozen until it reports (except R-PT006). Success closes the question. Failure shows the reason in the question, re-arms Cancel at once and the other answers once the reason is on screen (R-45WFZ), except that an answer leaving it unknown whether its action took effect may close it instead (R-D49ES), and a refused sandbox removal that offers to forget the entry (R-ZSN74) is replaced by that question (R-TRBNN).`
   - Proposed summary addition (insert after `(except R-PT006).` and before `Success closes the question.`):
     `While it waits, the question shows a spinner and says "Working…", announced politely once per attempt.`
   - Proposed detail addition (new paragraph after current detail):
     `While an attempt is out, the question displays a non-interactive "Working…" status row beside a spinner. The words are announced politely once per attempt, also when a retry says the same thing. The line takes no keyboard focus or scroll stop, and goes when the attempt settles.`
   - `enforced_by`: add the new `prompt_tests.rs` tests.
2. **`R-NEW-HELP` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`, "Hover and focus help")** — added in PR 2:
   - Current text: no current rule.
   - Proposed summary:
     `R-NEW-HELP: A press on an unavailable (disabled or busy) shared control with hover help shows that help at once, or keeps it if it already shows, as pointer help; any other press puts help away.`
   - Proposed detail:
     ``This applies when the unavailable control is the innermost one with help under the pointer (a secondary press that opens a surrounding layer's menu still puts help away when that layer opens). Its help replaces another control's, focus help included, and goes when the pointer leaves. A control that refuses but still takes the click (`Button::refused`) handles the click itself and is not unavailable here. Neither are the locked answers of a chat form, whose help only names the action.``
   - `enforced_by`: the new `components/tests/hover_help.rs` tests.
3. **`R-MJM9P` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`)** — edited in PR 2:
   - Current summary:
     `Escape with no layer open, or a press, puts focus help away until focus next lands (except an Escape swallowed by the after-close guard or taken by active dictation or by a direct-agent prompt editor or its form's buttons, R-X7RG1).`
   - Proposed summary:
     `Escape with no layer open, or a press, puts focus help away until focus next lands (except an Escape swallowed by the after-close guard or taken by active dictation or by a direct-agent prompt editor or its form's buttons, R-X7RG1, and a press on the unavailable control whose help shows, which keeps it as pointer help, R-NEW-HELP).`
   - Proposed detail addition (appended):
     `A press on the unavailable control whose focus help shows keeps that help and makes it the pointer's, so it goes when the pointer leaves (R-NEW-HELP).`
4. **`R-KYSGE` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`)** — edited in PR 2:
   - Current detail sentence: `After a press on the control, help that returns before the pointer has moved stays down.`
   - Proposed detail replacement:
     `After a press on the control, unless that press showed or kept its help (R-NEW-HELP), help that returns before the pointer has moved stays down.`
     (Summary stays true.)
5. **`R-AXZPT` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`)** — edited in PR 2:
   - Current detail sentence:
     `A click that focuses a control does not show it, nor does a later key press on it, since only the move counts.`
   - Proposed detail replacement:
     `A click that focuses a control does not show help for that focus (a press on an unavailable control shows its pointer help, R-NEW-HELP), nor does a later key press on it, since only the move counts.`
     (Summary stays true.)
6. **`R-7WYCK` (`CONTRACT/desktop-chrome-and-ui.md`)** — edited in PR 2:
   - Current summary:
     `Hover text appears about 300 ms after the pointer rests or focus arrives, and at once when moving to another control while one shows.`
   - Proposed summary:
     `Hover text appears about 300 ms after the pointer rests or focus arrives, and at once when moving to another control while one shows or when an unavailable control is clicked (exceptions in detail).`
   - Proposed detail addition (appended):
     `A press on an unavailable (disabled or busy) control that has hover text shows it at once, or keeps it if it already shows. Two kinds of control are not unavailable in this sense: one that takes the click to explain itself, such as Launch on an incomplete form, and the locked answers of a direct agent's form, whose hover text only names the action.`
   - `enforced_by`: add the new `components/tests/hover_help.rs` test for clicking a disabled button before the hover
     delay.
7. **`R-NEW-COPY` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, "The component layer", after `R-KB6F9`)** —
   added in PR 3:
   - Current text: no current rule.
   - Proposed summary:
     ``R-NEW-COPY: A shared Copy button (`copy_button`) answers each click for about 1.5 seconds by showing and naming itself "✓ Copied", without changing size. It confirms only the text that click copied, and says the user clicked, not that the clipboard took the text (R-3FK26). `copy_button_then` leaves the confirmation to its owner.``
   - `enforced_by`: the new `components/tests/copy_button.rs` tests.
8. **`R-NEW-FOCUS` (`CONTRACT/session-view.md`, "The bottom bar", after `R-HD5JQ`)** — added in PR 3:
   - Current text: no current rule.
   - Proposed summary:
     `R-NEW-FOCUS: Clicking the top row's text size buttons or the bottom bar's directory and command fields leaves keyboard focus where it was, on every platform. Tab still reaches them, and one that Tab focused keeps focus (R-QTNR6).`
   - `enforced_by`: the `header_tests.rs` and `details_tests.rs` cases PR 3 adds.

### Concern checklist

- **Root `INTERNALS.md` concern triggers**:
  - `R-3BX7G` (helm–supervisor wire): No — GUI-only changes; no helm–supervisor messages or stored launches change.
  - `R-6D400` (terminal and agent host wire): No — no terminal-host or agent-host wire frames, hello negotiation,
    adoption, or checkpoints change.
  - `R-RDJKN` (release site and web): No — nothing fetched from `get.farhelm.io` / `farhelm.io` or sent to feedback
    changes.
  - `R-ZM4W8` (persisted state): No — all new state is in memory; no database schema, file format, state-directory
    layout, or persisted default changes.
  - `R-QMPWJ` (running sessions): No — no session launch/resume format or path changes.
  - `R-C5698` (installer and updater layout): No — no installer, updater, Mac bundle, or release-site layout changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`)**:
  1. Older/newer component wire, schema, or default compatibility: No.
  2. Surviving restart or running sessions after update: No.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No — terminal focus is kept, and no input
     changes.
  5. Outbound connection, credential flow, trust decision, or destructive action: No — destructive confirmation prompts
     keep all existing consent, precondition, refusal, and reply-bound guards intact (`CONTRACT/destructive-consent.md`,
     `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` opened and verified).
  6. Per-harness or per-provider branch outside mapped places (`R-48XTJ`): No — `Prompt` uses a single shared
     `"Working…"` progress line with no per-provider or per-harness branching.
- **Short UI operations**: Yes — opened `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-GYPW2`, `R-TRBNN`,
  `R-VMEW7`). Confirming a fallible question stays modal with answers and dismissals held until the helm answers or hits
  its 20-second `HOST_REPLY_BOUND`; PR 1 preserves that modal wait while showing live progress rather than closing early
  and creating unapproved overlap. Clicking an unavailable control, a Copy button, a text-size button, or a bottom-bar
  copy field is an instant local UI operation with no async overlap window.

### Execution-time spec review

Run the whole-stack spec-compliance review once at delivery per `plans/.agents/executing.md`, "Executing one plan", step
11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up edits. Any rule change not
listed under `### Must change` that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
