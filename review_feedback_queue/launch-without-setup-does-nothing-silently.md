# 'Launch without' in the Restart setup question does nothing and says nothing when the form isn't ready

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Picking Grok or Antigravity opens a question that offers 'Launch without'. If the form cannot launch yet, for example
because the command is blank or the checkout folder is still being worked out, pressing it makes the question disappear
and nothing else happens. The ordinary Launch button would explain why.

## Details

Bucket: `other`. It is confusing, but nothing wrong starts and the next Launch press works or explains itself.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-launch-2/f3`, `gui-launcher-launch-3/f1`. Source and contract
analysis only, unless the text says otherwise.

Coverage check when recorded: R-5BEXS accepts that a fresh press is needed; it does not say the refusal is silent.

Location: `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:371`,
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:373`

'Launch without' (hook_question.rs, the .alternative in ask) calls continue_launch(.., setting_saved=false, ..).
continue_launch sets launcher.hook_question = None (373), then launches only if a launch was shown, refusal() is None
and the destination matches; its other branch is `else if setting_saved`, so here it falls through to cx.notify() alone.
launcher.pressed is not set, and the refusal alert in view.rs (the `alert` match, about 3125-3165) needs self.pressed or
a WakeRefusal note, so nothing is drawn.

Why it is reachable: (1) check_hook_question opens the question on the agent choice and tests only setup off, hint not
dismissed and layer open, never whether the draft can launch. (2) While the draft is refused, the render calls
show_launch(.., ready = refusal.is_none()) (view.rs:2682), which stores shown_launch None but leaves the answer enabled.
(3) retire_hook_answer returns early while tab and agent are unchanged, so a draft that becomes unlaunchable afterwards
keeps its question.

Routes from shipped controls: (a) Command tab, choose Agent type Grok (or Antigravity) while the command is still blank:
check_hook_question runs from that select (view.rs, on_agent handler), and the refusal is 'Enter an agent command before
launching' (request.rs:322). (b) Agent tab, pick Grok, then type a wrapper prefix or custom permission flags that do not
parse, or (c) choose a managed checkout whose preview is loading or failed (WAIT_FOR_PREVIEW), or (d) the chosen host
disconnects and cannot be woken ('Choose a connected host before launching').

Two narrower silent exits exist past the readiness check: press_at returns without a word when custom_chips_changed
(answer by keyboard while a custom-agent registry change is not yet on screen) or yolo_in_flight (a permanent YOLO write
still out after an edit retired its question). By then the question is already gone. With 'Set up and launch' those two
also skip the 'Restart setup saved' line.

Test gap: view_tests.rs hook_setup_launch_waits_for_consent_and_keeps_the_one_off_answer and the replace_with tests
press 'Launch without' only on a launchable draft.

Verify by reading, or: New, Command tab, leave the command blank, Agent type Grok with setup off, press Launch without.

Fix: in the not-launched, not-saved case set launcher.pressed = true when refusal() is Some, else say the settings
changed and to press Launch again; have press_at's two early returns do the same for an answer, or keep the question
open.

Confidence: confirmed from source; not executed.

Possible cover: R-5BEXS ('an unavailable draft or changed destination needs a fresh press') accepts not launching. It
does not say the refusal is silent; its detail specifies words only for the saved case.

An empty folder is not such a refusal: no reason in request.rs mentions it.

An ordinary refused press sets pressed (view.rs:1727), which draws the alert. R-Q8HQG (CONTRACT/session-creation.md)
says every refused draft launch shows an alert starting 'Not launched.'. R-NGHY8 calls the loading-preview case a
refusal. The YOLO question handles the same case with a message (stale_permanent_answer).
