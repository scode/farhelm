# Enter on the Grok or Antigravity agent button never launches, even with Restart setup on

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In the launcher, Enter on an agent button is meant to choose that agent and launch in one keystroke. For Grok and
Antigravity it only chooses. If Restart setup is already on, no question appears either, so the key looks ignored, and
pressing it again is ignored every time. The user has to move to Launch or another field.

## Details

Bucket: `other`. Only the keyboard path is affected, moving to Launch works, and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-3/f2`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/view/choices.rs:132`

The harness chips' Enter runs on_change then on_enter synchronously (components/mod.rs:527-546 enter_choice;
radio_group.rs key/choose, where only a real radio skips an already chosen option, and these chips are a button group,
choices.rs:386-392). on_change calls choose_harness, which ends in check_hook_question (choices.rs:119-133). That sets
hook_question = Some(.. inline: None) and starts an asynchronous settings read (view/hook_question.rs:165-222) unless
the hint was dismissed. on_enter then calls press_after_choice -> press_current -> press_at, which returns with no
message because hook_answer_pending is true while the read is out (view.rs:1576-1580; hook_question.rs
hook_answer_pending). When the read answers that setup is on, or fails, the callback only clears hook_question; the
swallowed press is not resumed. A second Enter on the same chip re-picks it and starts another read, so it can never
launch from there. The same happens after the user answered Cancel. R-YPHS5 (CONTRACT/launcher-composer.md): 'Enter on
one applies that choice and then launches through the ordinary Launch path, or shows its refusal beside Launch';
hook_question.rs's own doc says a failed read 'leaves ordinary launching available'. The rule's test,
view_tests.rs::enter_on_a_harness_chip_chooses_it_and_presses_launch, uses Claude, which has no setup read.

Verify: with /api/agent-hook-setup/grok answering enabled:true, focus the Grok chip and press Enter twice; no create is
sent.

Fix: remember a press that arrived while the read was out (with its mark and shown source consent) and continue it when
the read ends without a question, or do not re-read for an already chosen agent whose setup is known on.

Confidence: confirmed from source.

Possible cover: none known; R-XCQ5R requires the offer only once settings confirm setup is off.
