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
