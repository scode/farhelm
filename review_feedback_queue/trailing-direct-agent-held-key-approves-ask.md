# Held auto-repeating keys can approve a direct-agent permission request once the 400 ms guard elapses

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Holding down a permission shortcut key (`y`, `a`, `n`, `1`–`9`, or `Alt+1`–`9`) while or right after a direct-agent
permission request appears allows key auto-repeat to answer and potentially approve the request once the 400 ms safety
guard elapses, instead of requiring a fresh key press. Bucket has mild uncertainty on how often a user holds one of
those keys across 400 ms.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### DirectAgentView::key_down ignores event.is_held, allowing held auto-repeat keys to approve permission requests

Reviewer record `g20/f5` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:1333-1404 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: highest (security/consent: an
auto-repeating held key crossing the 400 ms ask guard can approve an agent's permission request without a fresh press;
note uncertainty as to whether a real user holds `y`/`a`/`1`/`Alt+1` across a 400 ms window, though `R-9K1CK` explicitly
treats held-key confirmation as a consent guard — recording highest per unattended-review rule to surface uncertainty
with the higher bucket) **Confidence**: confirmed **TLDR**: Holding down a permission shortcut key (`y`, `a`, `n`,
`1`–`9`, or `Alt+1`–`9`) while or right after an agent permission prompt appears allows key auto-repeat to answer and
potentially approve the prompt once the 400 ms guard elapses, instead of requiring a fresh key press. **Details**:
`DirectAgentView::key_down` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1380-1404`) passes `&event.keystroke` to
`self.ask_key(keystroke, window, cx)` and never checks `event.is_held`. `ASK_GUARD` (400 ms) is specifically intended to
stop a key already in motion from approving an unread permission request (`view.rs:300-303`), yet a key held down before
or during the request's arrival continues generating auto-repeat `KeyDownEvent`s with `is_held == true` after 400 ms and
immediately invokes `self.answer_rendered(index, cx)` (including `AllowOnce` or `AllowAlways` on `y`, `a`, or digit
keys). (Revised after finishing `view.rs`: verified that `TextInputEvent::Submitted { held: false }` at `view.rs:2304`
DOES properly ignore held Enter; only `key_down`/`ask_key` misses `event.is_held`.) **How to verify**: Inspect
`view.rs:1380-1404` vs `view.rs:2304`: `event.is_held` is never checked in `key_down` before calling `self.ask_key` and
`self.answer_rendered`. **Fix**: Ignore `event.is_held` for permission-answering keys in `DirectAgentView::key_down`
(`if !event.is_held && let Some(index) = self.ask_key(...)`). **possible_cover**: none **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules because R-9K1CK treats held-key rejection as a consent
guard on permission approval.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f5` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 23

## Follow-up through f677bd92

Clicking a model while holding a filter letter can let the next key repeat approve an already waiting request.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### A held model filter key can approve a pending permission request after a setting click

Reviewer `slash/l69`, log line 163, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1733-1739`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
Clicking a model or effort while still holding a letter used to filter the choices can also answer a waiting permission
question. A repeated letter can grant “Allow always” with no separate press to approve.

Details: Reviewed crates/gui/farhelm-gui/src/direct_agent/view.rs:1667-1679,1710-1712,1733-1739 introduces a click
dispatch that clears the editor with the ask still waiting. With focus in the composer and a settled request offering
AllowAlways, a plain a in a nonempty model filter edits the filter (tip view.rs:1674-1716,1743-1746). A choice
containing that letter remains clickable (slash.rs:272-301,812-826). The click sends SetConfigOption and clears text
(tip view.rs:1941-1953,1990-1992,2049-2054). The floating menu leaves editor focus intact (slash.rs:603-619,631-638,
layers.rs:1585-1589,1674-1686). On shipped Linux Wayland vendor/gpui-pre-linux/src/linux/wayland/client.rs:2274-2336 the
timer repeats the original KeyDownEvent with is_held true while the key stays down and the window retains keyboard
focus. No other key press is needed. The surface captures the repeat (tip view.rs:3720,1723-1746) without testing
is_held. The same ask still meets its 400 ms guard and text is now empty, so :1656-1716 maps the repeat to AllowAlways
and :1643-1650,1612-1626 forwards the drawn answer. Supervisor direct_agent/acp.rs:2351-2365 permits a setting with a
pending ask, :2644-2664 exposes the option kind and :2311-2348 accepts the answer. The user made no new press after
editing. Ignore held key-downs for permission answers while keeping genuine text repeats available to the editor.

Check a held filter key across mouse selection with a settled request, verifying only the setting goes out.

Bucket: highest, unintended permission grant.

Confidence: confirmed by source under stated conditions, no execution or claim of what an agent subsequently does.
Caveats: requires key repeat enabled, an offered approval, and the key held through a click before repeat removes the
matching row. The normal Enter repeat guard at view.rs:2947-2954 does not apply.

R-N40W8 CONTRACT/direct-agents.md:33-35,147-156 protects typed input with an empty-editor check and a guard. Both can
pass, so this is an unintended authorization despite those checks, not an allegation that the timer is shortened.

R-9K1CK is specific to Enter.

possible_cover: R-5NHH8 CONTRACT/helm-connection.md:81-90,321-325 need not apply as the repeat can arrive after full
presentation. send/s35 is a separate Escape handling path. This concerns the new mouse setting action, not an isolated
pre-existing keyboard handler. proposed_drop: false. Basis: cited source and contracts. Verification at reviewed commit:
direct_agent/slash.rs:813-827 hooks the click into the new editor-clearing path.
direct_agent/view.rs:1340-1379,1384-1439,1451-1474,3217 captures unmodified letters independently of Enter. Tip
Cargo.toml:268-273 ships Wayland. vendor/gpui-pre-linux/src/linux/wayland/window.rs:1577-1598 calls the event handler
before text insertion. vendor/gpui-pre/src/window.rs:6509-6515,6672-6679,6727-6739 dispatches a key to the current focus
path even after redrawing. crates/gui/farhelm-gui/src/actions.rs:74-91,610-625 guards specific bindings, and
focus.rs:317-350 explicitly retires the closing-key guard on click. components/option_row.rs:202-216 prevents the press
from moving editor focus. Direct-agent tests at tip :4228-4275 assert the cleared but focused editor after a model
click, and :1620-1652 check the timer and draft separately. No fresh key-down, dirty frame, second user action after the
click, or new permission request is needed. The original question can remain present and settled throughout, including
after a redraw. The security consequence is the permission answer sent, not an assertion about subsequent agent
execution. Highest retained.
