# Holding Escape to remove one queued prompt can remove others and interrupt the send

Reviewed commit: 453f7e5eeff9b78ed802ad2599ef2cdb984493b8

## TLDR

With auto-repeat, holding Escape can remove several queued prompts and then stop running commands.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s35`, log line 107, reviewed `453f7e5eeff9b78ed802ad2599ef2cdb984493b8`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1559-1563,1596-1604,3005-3007`

TLDR One held Escape can drop more queued prompts than intended and then stop work even before the first turn appears.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: GUI direct_agent/INTERNALS.md:125-126 R-DBDAA “Escape takes back
one local prompt per press.” With a prompt sending, view.rs:1369-1377,1423-1437,1550-1551 queues the next Enter locally.
An empty-editor Escape removes the newest. focus.rs:317-338 swallows repeats after a layer closed, not a queue pop.
actions.rs:610-624,798-834 omits the input Escape action from once-per-press filtering. gpui-base 0.9.1
src/input/base/state.rs:212 binds Escape and GUI components/text_input.rs:1055-1063 checks only empty text. Thus each
repeat pops another prompt, then invokes cancel_turn on the in-flight send. A slow host can receive that cancel after
the prompt even if no echo has returned. Supervisor acp.rs:2292-2309 applies it to any open turn.

R-7SXR6 CONTRACT/harness-antigravity.md:229-231 says cancellation also ends background commands.

Bucket highest pending independent assessment for loss of queued work or a running process. Confirmed conditional source
path with auto-repeat events, platform incidence not observed. The queue pop predates the patch. The explicit
one-per-press rule and cancellation before the first visible turn are new.

Check held repeats in an empty composer with a pending send and multiple queued prompts. Filter repeats for editor
Escape that took a prompt back until the next fresh press.

possible_cover R-REG31 CONTRACT/keyboard-focus.md:74-75,396-402 addresses only layer dismissal.

R-HCKBW covers the turn a requested cancel acts on. Neither describes an auto-repeat turning a single queue removal into
cancellation. Distinct from s5, no background update or stale render needed. proposed_drop false. Shipped-source premise
at tip: Cargo.toml:294-297 uses the vendored GPUI. vendor/gpui-pre-linux/src/linux/wayland/client.rs:2230-2234,2274-2333
schedules repeats for nonmodifier keys with the same keystroke, is_held true, when repeat rate is nonzero and focus and
key hold continue. This establishes a repeat source without assuming a vendor agent behavior. GUI
direct_agent/tests.rs:671-690 uses three distinct presses. The parent of 453f7e5eeff9b78ed802ad2599ef2cdb984493b8
view.rs:1539-1544,1569-1576 already dropped multiple prompts on repeat but returned with no known turn. The change now
allows an unintended cancel while the first echo is still in flight. No event timing observed. Linux support and key
routing confirmed by Cargo.toml:268-275 (Wayland enabled) and
vendor/gpui-pre/src/window.rs:6576-6584,6601-6605,6653-6668 (interception then binding dispatch).

R-TJPYT GUI focus/INTERNALS.md:126-130 concerns a focus handoff, absent here. There is a parallel Ctrl+C path on the
same platform. With a draft and a slow earlier send, components/text_input.rs:1067-1075 maps the Copy action with empty
selection to view.rs:1568-1585,3008-3010. The first Ctrl+C clears the text, the auto-repeat now sees an empty field and
sends the early interrupt. Neither action is listed in actions.rs:798-834. R-DBDAA's explicit “one local prompt per
press” is specific to Escape. The analogous draft case illustrates the shared missing repeat filter. No claim that
Ctrl+C removes queued prompts. Address both at the composer’s key handling scope so ordinary text-field shortcuts remain
unchanged. Unlike s5 this can occur on unchanged host state with no intervening repaint race. Recovery and scope:
view.rs:1539-1551 empties the editor and stored draft on submission. :1812-1820 only reads current queue entries, the
outstanding send, previously cleared draft text and transcript prompts. :1560 pops without putting the prompt in cleared
history. Extra removed prompts therefore no longer appear in Up history, unlike a Ctrl+C-cleared draft. See parent
direct_agent/INTERNALS.md:118-124 vs new :123-126 for the precise per-press wording. The comparison with
tests.rs:775-829 shows the newly cancellable pre-echo interval is covered for a fresh press only. A single uninterrupted
attachment suffices (farhelm-helm-client/src/terminal.rs:289-299,859-875). If held key-downs were each intended to count
as a fresh press the contract needs clarification, but actions.rs:797-809 and focus.rs:330-337 distinguish fresh presses
from repeats. Highest for possible nontrivial queued text loss and process termination. The extra text loss itself
predates the change. proposed_drop false.
