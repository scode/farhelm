# Refused fallible prompts re-arm consequential answers before presentation

Reviewed commit: 404271a3278cb90debdd539acf7b071c8318d0cf

## TLDR

When a fallible confirmation fails (such as host removal, permanent YOLO approval, or all-hosts hook setup), pressing
Enter or Space as the refusal arrives can immediately retry the refused action — or fire another focused answer like
"Remove, don't ask again" — while the buttons still look busy and before the refusal reaches the screen.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty: borderline between `highest` and `high`. Kept in `highest` under the unattended trailing-review rule
because an unshown re-armed button can fire "Remove, don't ask again", "Always allow YOLO on this host", or "Set up and
launch" (including Replace with deletion) before the user sees the refusal or active buttons. Triage can lower it if
that timing window on an already-opened prompt is judged `high`.

### Refused fallible prompt re-arms consequential answers before presentation

Reviewer record `visible-ctrl/f2` (finding, log line 2); location: `crates/gui/farhelm-gui/src/prompt.rs:886`.

Reviewed commit: 404271a3278cb90debdd539acf7b071c8318d0cf Suggested bucket: highest (borderline with high: an unshown
re-armed button can trigger "Remove, don't ask again", "Always allow YOLO on this host", or "Set up and launch"
including Replace with deletion while the user still sees busy buttons and has not seen the refusal; recorded as highest
per unattended-review policy) Confidence: confirmed Proposed drop: none Possible cover: none TLDR: When a fallible
confirmation fails (such as host removal, permanent YOLO approval, or all-hosts hook setup), pressing Enter or Space
right as the refusal arrives can immediately retry the refused action — or fire another focused answer like "Remove,
don't ask again" — while the user still sees busy buttons and has not seen the refusal or that the controls became
active again. Details: Commit 404271a3278cb90debdd539acf7b071c8318d0cf updated `R-GYPW2`, `R-VMEW7`, and `R-53Q3V` in
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` to clarify that after a refusal on a fallible prompt, focus may stay on
the refused answer (inline prompts always; centered prompts after intervening input per R-53Q3V) or on another answer
the user tabbed to while busy (such as "Remove, don't ask again"), where a fresh Enter runs that answer. In
`crates/gui/farhelm-gui/src/prompt.rs:886-917`, `Prompt::settle` clears `self.in_flight = false` and stores
`self.reason = Some(reason)` on failure without incrementing `self.wording`. In `Prompt::answer` (`prompt.rs:836-858`),
the presentation check `let unseen = self.wording != self.drawn_wording;` is therefore false as soon as `settle` runs
(`self.wording` is only bumped in `build` at line 1822, `reword` at line 1021, and line 1407). Concrete trigger route
(source-verified, not executed): (1) Open the host remove confirmation
(`crates/gui/farhelm-gui/src/hosts/remove.rs:294,324`) and press Enter on `Remove`, freezing all buttons as
`.busy(true)`. (2) While busy, press Shift-Tab to focus `Remove, don't ask again` (drawn busy/inactive), or press
Escape/click the veil (counting as moving on under R-53Q3V so focus remains on `Remove`). (3) The helm refuses the
removal; `Prompt::settle(Some(reason))` sets `in_flight = false`, keeps focus on the focused non-Cancel answer, and
notifies without bumping `self.wording`. (4) Before GPUI presents the newly drawn frame showing the refusal and re-armed
buttons, the user presses Enter or Space. GPUI redraws the dirty window with `busy = false` (re-attaching `on_click` in
`Prompt::render`, `prompt.rs:1046-1099`) and dispatches the key; `Prompt::answer` sees `in_flight == false` and
`unseen == false`, immediately firing `Remove, don't ask again` (permanently disabling host-removal confirmations and
removing the host) or retrying `Remove`. The same unpresented re-arming affects inline fallible prompts
(`Always allow YOLO on this host` in `launcher/view/yolo_question.rs:514` and `Set up and launch` in
`launcher/view/hook_question.rs:314`), where focus always remains on the pressed answer after refusal (R-VMEW7). Note
that `a_failing_confirming_answer_keeps_a_centered_question_up_with_the_reason`
(`crates/gui/farhelm-gui/src/prompt_tests.rs:2334`) uses `keys(cx, "enter")`, which calls `show_next_frame` first and so
never exercises raw input beating presentation. Violates R-TS3VJ (`prompt/CONTRACT.md`) and leaves the busy-to-enabled
transition unguarded unlike commits 6aeca1bf5b and 15726900db. Verification: after
`settle_attempt(cx, &attempts, Some(refusal()))` in `prompt_tests.rs` (without calling `show_next_frame`), send raw
`cx.simulate_keystrokes("enter")` and assert no retry ran until after `show_next_frame(cx)`. Fix: increment
`self.wording += 1` in `Prompt::settle` when `reason.is_some()` (keeping Cancel exempt via `which != Which::Cancel` in
`Prompt::answer` so Cancel/Escape still dismisses immediately, while consequential re-armed answers wait for
`when_shown`), and reflect that presentation requirement in `R-VMEW7`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `visible-ctrl/f2` (finding), group `visible-ctrl`, findings log line 2
